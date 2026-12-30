# Every link between the levels

What should lead to what, and whether it has in 33 battles. The "times" say how often something came of the cause, out of how often it happened. The rules are in [causes and effects](causes.md#every-expected-link).

This file is written by `cargo test --release -p simulation --test expected -- --ignored`.

## Without effect: 34

The cause happened, but nothing came of it.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: reads a Report | Company: no truck gets through | 0 of 42243 |
| Company: is still hungry or cold | Platoon: men fall sick | 0 of 16 |
| Platoon: is attacked | Company: runs short of rounds | 0 of 8356 |
| Platoon: attacks | Company: runs short of rounds | 0 of 665 |
| Platoon: attacks | Soviet group: run short of rounds | 0 of 665 |
| Platoon: takes a Strategic Point | Soviet commander: loses a depot | 0 of 88 |
| Squad: runs | Squad: its leader's Standing falls | 0 of 29 |
| Branch General: a day begins | Squad: their Standing rises | 0 of 105 |
| Squad: the player does a job | Squad: their Standing rises | 0 of 92 |
| Squad: the player runs from the enemy | Squad: their Standing falls | 0 of 1 |
| Squad: the player runs from the enemy | Platoon: punishes them | 0 of 1 |
| Soviet commander: a truck is lost | Soviet group: run short | 0 of 69 |
| Soviet group: take a Strategic Point | Company: no truck gets through | 0 of 147 |
| Soviet group: run short of food or winter equipment | Soviet group: are hungry or cold | 0 of 38 |
| Soviet group: run short | Soviet commander: a truck for them is loaded | 0 of 39 |
| Soviet group: attack | Soviet group: go over into the next Sector | 0 of 28545 |
| Branch General: the day ends | Branch General: punishes a Platoon Leader | 0 of 126 |
| Company: goes back | Soviet commander: a truck is lost | 0 of 368 |
| Branch General: the War begins | Company: reaches its first place | 0 of 31 |
| Soviet group: new ones arrive | Soviet group: a group joins another | 0 of 6771 |
| Soviet group: new ones arrive | Soviet group: take a Strategic Point | 0 of 6771 |
| Platoon: runs | Platoon: its leader tells the squads | 0 of 764 |
| Branch General: the War begins | Company: uses up the food and winter equipment it began with | 0 of 31 |
| Soviet group: new ones arrive | Soviet group: use up the food and winter equipment they came with | 0 of 6771 |
| Company: obeys once its commander is punished | Company: reaches the place | 0 of 6 |
| Company: obeys once its commander is punished | Platoon: is attacked where it was sent | 0 of 6 |
| Company: obeys once its commander is punished | Platoon: takes a Strategic Point | 0 of 6 |
| Company: obeys once its commander is punished | Platoon: its leader tells the squads | 0 of 6 |
| Company: obeys once its commander is punished | Company: passes it on to the player's platoon | 0 of 6 |
| Company: obeys once its commander is punished | Company: writes what it sees from there | 0 of 6 |
| Company: obeys once its commander is punished | Soviet commander: sends a group against it | 0 of 6 |
| Company: obeys once its commander is punished | Soviet commander: a truck is lost | 0 of 6 |
| Soviet group: tanks go on alone | Soviet commander: a truck for them is loaded | 0 of 137 |
| Soviet group: tanks go on alone | Platoon: its anti-tank gun fires | 0 of 137 |

## Never happened: 5

The cause didn't happen in any of these battles.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Company: no truck gets through | Company: runs short | 0 of 0 |
| Company: runs short of rounds | Platoon: its fight ends another way | 0 of 0 |
| Soviet commander: loses a depot | Soviet commander: the trucks there are lost | 0 of 0 |
| Soviet group: are still hungry or cold | Soviet group: lose men or Morale | 0 of 0 |
| Soviet group: come from the next Sector | Soviet group: there are more men here | 0 of 0 |

## Working: 354

Something came of it at least once.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: sends an Order to a company | Company: the Order arrives | 1048 of 1252 |
| Branch General: sends an Order to a company | Company: a Runner takes it, because nothing else gets there | 151 of 1252 |
| Branch General: sends an Order to a platoon | Platoon: the Order arrives | 98 of 103 |
| Branch General: sends an Order to a platoon | Platoon: a Runner takes it, because nothing else gets there | 4 of 103 |
| Branch General: calls for shells | Branch General: the guns fire | 844 of 845 |
| Branch General: the guns fire | Soviet group: lose men | 684 of 881 |
| Branch General: the guns fire | Soviet group: lose Morale | 706 of 881 |
| Branch General: the guns fire | Platoon: loses men or Morale to its own guns | 5 of 881 |
| Branch General: the guns fire | Squad: loses men or Morale to its own guns | 1 of 881 |
| Branch General: the guns fire | Branch General: a truck with new shells is loaded | 139 of 881 |
| Branch General: the guns get shells | Branch General: the guns fire | 141 of 704 |
| Branch General: sends engineers | Company: the engineers arrive | 265 of 327 |
| Branch General: sends engineers | Platoon: the engineers arrive | 56 of 327 |
| Branch General: sends a radio or its man | Company: the radio works again | 588 of 612 |
| Branch General: sends a radio or its man | Platoon: the radio works again | 16 of 612 |
| Branch General: sends the reserve | Platoon: new men arrive | 18 of 23 |
| Branch General: gives a company priority | Branch General: a truck for it is loaded | 61 of 73 |
| Branch General: removes or executes a commander | Company: every commander is more afraid | 43 of 44 |
| Branch General: removes or executes a commander | Company: commanders trust the Branch General less | 12 of 44 |
| Branch General: removes or executes a commander | Company: a Replacement takes over | 40 of 44 |
| Branch General: removes or executes a commander | Company: the company obeys what its commander refused | 6 of 44 |
| Branch General: executes a commander who did nothing wrong | Branch General: their own Standing falls | 4 of 6 |
| Branch General: reads a Report | Branch General: sends an Order | 659 of 42243 |
| Branch General: reads of enemies | Branch General: calls for shells | 832 of 13114 |
| Branch General: reads that a wire is cut | Branch General: sends engineers | 315 of 347 |
| Branch General: reads that a radio is lost | Branch General: sends a radio or its man | 600 of 804 |
| Branch General: reads that a company runs short | Branch General: gives it priority | 33 of 66 |
| Branch General: reads that a platoon needs help | Branch General: sends the reserve | 23 of 555 |
| Branch General: reads a Report | Branch General: a truck for that company is loaded | 1855 of 42243 |
| Branch General: reads a Report | Branch General: finds out that it was a lie | 3 of 42243 |
| Branch General: finds out about a lie | Platoon: its leader's Standing falls | 2 of 3 |
| Branch General: the day ends | Branch General: their Standing changes | 105 of 126 |
| Branch General: the day ends | Company: its commander's Trust changes | 105 of 126 |
| Branch General: the day ends | Company: its commander's Standing changes | 105 of 126 |
| Branch General: the day ends | Platoon: its leader's Standing changes | 11 of 126 |
| Branch General: the day ends | Squad: its leader's Standing changes | 8 of 126 |
| Branch General: the day ends | Branch General: a side wins | 21 of 126 |
| Branch General: the day ends | Branch General: the next day begins | 105 of 126 |
| Branch General: a side wins | Branch General: their Standing changes | 21 of 21 |
| Branch General: a day begins | Branch General: the depots are filled | 105 of 105 |
| Branch General: a day begins | Branch General: sends the day's Orders | 102 of 105 |
| Branch General: a day begins | Branch General: resets who has priority | 20 of 105 |
| Branch General: a day begins | Branch General: the day ends | 89 of 105 |
| Branch General: a day begins | Soviet commander: makes a plan | 105 of 105 |
| Branch General: a day begins | Platoon: its men trust their leader differently | 8 of 105 |
| Branch General: a day begins | Company: a radio breaks by itself | 86 of 105 |
| Branch General: a day begins | Platoon: a radio breaks by itself | 8 of 105 |
| Branch General: the depots are filled | Branch General: a truck is loaded | 89 of 105 |
| Branch General: loses a depot | Branch General: the trucks there are lost | 1 of 1 |
| Branch General: a truck is loaded | Company: gets supplies | 2116 of 2931 |
| Branch General: a truck is loaded | Branch General: the guns get shells | 704 of 2931 |
| Branch General: a truck is loaded | Branch General: the truck is lost | 58 of 2931 |
| Branch General: a truck is lost | Company: runs short | 2 of 62 |
| Branch General: the War begins | Soviet commander: makes a plan | 31 of 31 |
| Branch General: the War begins | Branch General: sends the first Orders | 20 of 31 |
| Company: an Order arrives | Company: reaches the place | 656 of 1169 |
| Company: an Order arrives | Company: its commander refuses | 24 of 1169 |
| Company: an Order arrives | Company: goes back | 291 of 1169 |
| Company: an Order arrives | Company: confirms it | 1138 of 1169 |
| Company: an Order for a Patrol arrives | Company: sends a Patrol | 83 of 91 |
| Company: an Order arrives | Platoon: attacks | 155 of 1169 |
| Company: an Order arrives | Platoon: is attacked where it was sent | 449 of 1169 |
| Company: an Order arrives | Platoon: takes a Strategic Point | 51 of 1169 |
| Company: an Order arrives | Company: passes it on to the player's platoon | 14 of 1169 |
| Company: passes on an Order | Platoon: the Order arrives | 19 of 22 |
| Company: passes on an Order | Platoon: a Runner takes it, because nothing else gets there | 2 of 22 |
| Company: a Runner takes an Order | Company: the Order arrives | 120 of 151 |
| Company: a Runner takes an Order | Company: the Order is lost | 26 of 151 |
| Company: its commander refuses | Company: the commander's Standing falls | 16 of 24 |
| Company: its commander refuses | Company: the company obeys once they are punished | 5 of 24 |
| Company: its commander lies | Company: the commander's Standing falls | 201 of 1271 |
| Company: goes back without an Order | Company: the commander's Standing falls | 223 of 326 |
| Company: its commander's Standing falls | Branch General: removes them | 26 of 234 |
| Company: goes back | Company: writes about it | 326 of 368 |
| Company: goes back | Company: reaches the place | 185 of 368 |
| Company: goes back | Platoon: is attacked where it went | 151 of 368 |
| Company: goes back | Company: tells the player's platoon to go back | 8 of 368 |
| Company: reaches a place | Company: writes about it | 844 of 844 |
| Company: writes a Report | Branch General: reads it | 41297 of 42466 |
| Company: writes a Report | Company: the Report is lost | 905 of 42466 |
| Company: sends a Runner with a Report | Platoon: loses a man for it | 516 of 42466 |
| Company: its commander trusts the Branch General less | Company: refuses an Order | 33 of 361 |
| Company: its commander's Trust changes | Platoon: its Morale at rest changes | 772 of 896 |
| Company: its commander is more afraid | Company: lies in a Report | 185 of 387 |
| Company: its commander is more afraid | Platoon: men run later, but more at once | 225 of 387 |
| Company: a wire is cut | Company: its Reports go by Runner | 274 of 321 |
| Company: a wire is cut | Company: its Orders come by Runner | 8 of 321 |
| Company: a wire is cut | Company: it is mended | 212 of 321 |
| Company: its radio is lost | Company: its Reports go by Runner | 670 of 775 |
| Company: its radio is lost | Company: its Orders come by Runner | 55 of 775 |
| Company: its radio is lost | Company: it works again | 141 of 775 |
| Company: engineers arrive | Company: the wire is mended | 157 of 265 |
| Company: engineers arrive | Company: a bunker is rebuilt | 70 of 265 |
| Company: engineers arrive | Company: they go back once nothing is left to repair | 256 of 265 |
| Company: a bunker is rebuilt | Company: the engineers go back | 58 of 216 |
| Company: the wire is mended | Company: the engineers go back | 98 of 213 |
| Company: sends a Patrol | Company: writes what it saw | 83 of 83 |
| Company: sends a Patrol | Company: raids Soviets who rest | 12 of 83 |
| Company: sends a Patrol | Company: the Patrol is caught | 12 of 83 |
| Company: sends a Patrol | Platoon: gives men for it, and gets them back | 83 of 83 |
| Company: its Patrol raids Soviets | Soviet group: lose men | 12 of 12 |
| Company: its Patrol raids Soviets | Soviet group: lose Morale | 12 of 12 |
| Company: its Patrol raids Soviets | Company: the Patrol is caught | 9 of 12 |
| Company: its Patrol raids Soviets or is caught | Company: writes about it | 24 of 24 |
| Company: its Patrol raids Soviets or is caught | Platoon: gets back those who are left | 21 of 24 |
| Company: gets supplies | Platoon: gets new men | 1178 of 2121 |
| Company: gets supplies | Platoon: the player's platoon gets new men | 15 of 2121 |
| Company: gets supplies | Company: has enough again | 31 of 2121 |
| Company: gets supplies | Company: runs short later | 31 of 2121 |
| Company: runs short | Company: asks for supplies | 53 of 70 |
| Company: runs short of food or winter equipment | Company: is hungry or cold | 4 of 70 |
| Company: runs short | Company: has enough again | 62 of 70 |
| Company: is hungry or cold | Platoon: loses Morale | 11 of 12 |
| Company: is fed and warm again | Platoon: gains Morale | 5 of 5 |
| Platoon: is attacked | Platoon: loses men | 6753 of 8356 |
| Platoon: is attacked | Platoon: loses Morale | 6561 of 8356 |
| Platoon: is attacked | Soviet group: lose men | 6956 of 8356 |
| Platoon: is attacked | Soviet group: lose tanks | 1129 of 8356 |
| Platoon: is attacked | Soviet group: lose Morale | 6896 of 8356 |
| Platoon: is attacked | Squad: loses men or Morale | 86 of 8356 |
| Platoon: is attacked | Squad: runs | 10 of 8356 |
| Platoon: is attacked | Platoon: a bunker is lost | 833 of 8356 |
| Platoon: is attacked | Company: a wire is cut | 321 of 8356 |
| Platoon: is attacked | Platoon: its own wire is cut | 18 of 8356 |
| Platoon: is attacked | Platoon: its radio is lost | 10 of 8356 |
| Platoon: is attacked | Platoon: its leader falls | 21 of 8356 |
| Platoon: is attacked | Platoon: the fight ends | 7589 of 8356 |
| Platoon: is attacked | Soviet group: their tanks shell it | 4589 of 8356 |
| Platoon: attacks | Soviet group: lose men or Morale | 429 of 665 |
| Platoon: attacks | Platoon: loses men or Morale | 630 of 665 |
| Platoon: attacks | Platoon: the fight ends | 645 of 665 |
| Platoon: is attacked | Soviet group: run short of rounds | 12 of 8356 |
| Platoon: loses men | Platoon: men run | 6366 of 17106 |
| Platoon: loses Morale | Platoon: men run | 14233 of 51343 |
| Platoon: loses Morale | Platoon: surrenders when it is surrounded | 367 of 51343 |
| Platoon: loses men | Company: goes back without an Order | 3453 of 17106 |
| Platoon: loses men | Company: its commander's Trust changes | 2655 of 17106 |
| Platoon: loses men | Company: writes how many | 9178 of 17106 |
| Platoon: loses men | Company: the radio or its man is lost | 4055 of 17106 |
| Platoon: loses men | Branch General: the day ends worse | 4380 of 17106 |
| Platoon: men run | Platoon: fewer are left to fight | 2728 of 3557 |
| Platoon: runs | Platoon: others in the company lose Morale | 630 of 764 |
| Platoon: runs | Platoon: the rest of the company runs | 66 of 764 |
| Platoon: runs | Company: writes about it | 757 of 764 |
| Platoon: runs | Platoon: goes back to its post when it is calm | 632 of 764 |
| Platoon: surrenders | Company: writes about it | 131 of 133 |
| Platoon: surrenders | Platoon: loses its men | 92 of 133 |
| Platoon: beats off an attack | Platoon: gains Morale | 4181 of 4182 |
| Platoon: beats off an attack | Soviet group: retreat | 4058 of 4182 |
| Platoon: beats off an attack | Soviet group: surrender when they are surrounded | 87 of 4182 |
| Platoon: beats off an attack | Soviet group: their tanks go on alone | 23 of 4182 |
| Platoon: beats off an attack | Soviet commander: plans something else | 1187 of 4182 |
| Platoon: a fight ends | Company: writes about it | 5769 of 8704 |
| Platoon: loses its position | Platoon: loses Morale | 723 of 2392 |
| Platoon: loses its position | Soviet group: gain Morale | 2382 of 2392 |
| Platoon: loses its position | Platoon: surrenders when it is surrounded | 80 of 2392 |
| Platoon: loses its position | Platoon: goes back to its post later | 1038 of 2392 |
| Platoon: strikes back at once | Platoon: the second fight ends | 469 of 487 |
| Platoon: goes back to its post | Platoon: is attacked there | 254 of 2049 |
| Platoon: loses a bunker | Platoon: the fight ends | 1019 of 1118 |
| Platoon: its anti-tank gun fires | Soviet group: lose tanks | 144 of 287 |
| Platoon: its anti-tank gun fires | Soviet group: lose men or Morale | 202 of 287 |
| Platoon: its anti-tank gun fires | Platoon: tanks destroy the gun | 24 of 287 |
| Platoon: takes a Strategic Point | Platoon: gains Morale | 88 of 88 |
| Platoon: takes a Strategic Point | Branch General: the depots get a different share | 59 of 88 |
| Platoon: takes a Strategic Point | Branch General: the day ends another way | 68 of 88 |
| Platoon: an Order arrives | Platoon: its leader tells the squads | 8 of 118 |
| Platoon: an Order arrives | Platoon: writes back | 97 of 118 |
| Platoon: an Order arrives | Platoon: goes back | 8 of 118 |
| Platoon: a Runner takes an Order | Platoon: the Order arrives | 1 of 6 |
| Platoon: a Runner takes an Order | Platoon: the Order is lost | 3 of 6 |
| Platoon: writes a Report | Branch General: reads it | 924 of 983 |
| Platoon: writes a Report | Platoon: the Report is lost | 19 of 983 |
| Platoon: its leader lies | Platoon: the leader's Standing falls | 24 of 134 |
| Platoon: its leader's Standing falls | Branch General: punishes them | 4 of 4 |
| Platoon: its leader commands a squad | Squad: does it | 643 of 1595 |
| Platoon: its leader commands a squad | Squad: refuses | 457 of 1595 |
| Platoon: its leader praises or blames a squad | Platoon: the squads trust them differently | 68 of 323 |
| Platoon: the squads trust their leader less | Squad: refuses | 34 of 58 |
| Platoon: the squads trust their leader differently | Squad: its Morale changes | 70 of 76 |
| Platoon: its leader tells a squad something | Squad: the Order arrives | 52 of 58 |
| Platoon: its leader tells a squad something | Platoon: the Runner falls and the Order is lost | 2 of 58 |
| Platoon: sends a squad more men | Squad: gets them | 1 of 1 |
| Platoon: reads a squad's Report | Platoon: sends it more men | 1 of 619 |
| Platoon: its wire is cut | Platoon: its messages go by Runner | 39 of 68 |
| Platoon: its wire is cut | Platoon: it is mended | 56 of 68 |
| Platoon: its radio is lost | Platoon: its messages go by Runner | 25 of 34 |
| Platoon: its radio is lost | Platoon: it works again | 17 of 34 |
| Platoon: engineers arrive | Platoon: the wire is mended | 56 of 56 |
| Platoon: engineers arrive | Platoon: they go back once it is mended | 55 of 56 |
| Platoon: its leader falls | Platoon: a sergeant takes over | 32 of 51 |
| Platoon: its leader falls | Platoon: the player becomes another leader | 19 of 51 |
| Platoon: new men arrive | Platoon: there are more of them | 24 of 25 |
| Platoon: new men arrive | Squad: gets some of them | 23 of 25 |
| Platoon: goes back | Platoon: writes about it | 27 of 29 |
| Squad: loses men | Platoon: loses them too | 534 of 536 |
| Squad: loses Morale | Platoon: loses Morale too | 1054 of 3160 |
| Squad: loses men or Morale | Squad: runs | 157 of 5644 |
| Squad: loses men or Morale | Platoon: goes back | 33 of 5644 |
| Squad: loses men or Morale | Platoon: writes about it | 120 of 5644 |
| Squad: runs | Platoon: fewer are left to fight | 26 of 29 |
| Squad: an Order arrives | Squad: its leader answers | 13 of 52 |
| Squad: its leader answers | Squad: their Standing changes | 51 of 125 |
| Squad: its leader writes a Report | Platoon: its leader reads it | 619 of 622 |
| Squad: its leader writes a Report | Squad: the Report is lost | 2 of 622 |
| Squad: its leader lies | Squad: their Standing falls | 9 of 104 |
| Squad: its leader's Standing falls | Platoon: punishes them | 2 of 3 |
| Squad: its leader falls | Squad: the player becomes another leader | 43 of 65 |
| Squad: its leader falls | Platoon: the player becomes the leader of a squad elsewhere | 22 of 65 |
| Squad: the player takes over there | Platoon: the player goes on in another platoon | 2 of 74 |
| Branch General: the War begins | Squad: its leader sends the player on a job | 3 of 31 |
| Branch General: a day begins | Squad: its leader sends the player on a job | 3 of 105 |
| Branch General: the War begins | Squad: their Standing rises | 1 of 31 |
| Squad: the player lets a job be | Squad: their Standing falls | 4 of 1015 |
| Squad: the player lets a job be | Platoon: punishes them | 30 of 1015 |
| Squad: the player leaves the squad | Squad: their Standing falls | 3 of 464 |
| Squad: the player leaves the squad | Platoon: punishes them | 15 of 464 |
| Soviet commander: makes a plan | Soviet group: new ones arrive | 136 of 136 |
| Soviet commander: makes a plan | Soviet group: move | 105 of 136 |
| Soviet commander: makes a plan | Soviet commander: their guns fire | 32 of 136 |
| Soviet commander: makes a plan | Soviet commander: a truck with shells is loaded | 89 of 136 |
| Soviet commander: sends a group to defend a place | Soviet group: go there | 143 of 150 |
| Soviet commander: the guns get shells | Soviet commander: the guns fire | 33 of 654 |
| Soviet commander: the guns fire | Platoon: a wire is cut | 68 of 225 |
| Soviet commander: the guns fire | Squad: loses men or Morale | 81 of 225 |
| Soviet commander: the guns fire | Squad: its leader falls | 6 of 225 |
| Soviet commander: the guns fire | Platoon: its leader falls | 1 of 225 |
| Soviet commander: a truck is loaded | Soviet group: get supplies | 1017 of 1898 |
| Soviet commander: a truck is loaded | Soviet commander: the guns get shells | 654 of 1898 |
| Soviet commander: a truck is loaded | Soviet commander: the truck is lost | 57 of 1898 |
| Soviet group: new ones arrive | Soviet group: there are more men | 6771 of 6771 |
| Soviet group: new ones arrive | Soviet group: there are more tanks | 2053 of 6771 |
| Soviet group: new ones arrive | Soviet group: gather for an attack | 1417 of 6771 |
| Soviet group: gather | Soviet group: set out to attack | 5528 of 6154 |
| Soviet group: move | Company: writes that it sees them | 4538 of 28545 |
| Soviet group: attack | Platoon: is attacked | 4312 of 5630 |
| Soviet group: attack | Soviet group: take a Strategic Point | 91 of 5630 |
| Soviet group: move | Branch General: a truck is lost | 40 of 28545 |
| Soviet group: attack | Soviet group: hold what they took | 581 of 5630 |
| Soviet group: move | Platoon: its anti-tank gun fires | 278 of 28545 |
| Soviet group: move | Soviet group: their tanks shell someone | 2851 of 28545 |
| Soviet group: move | Soviet commander: a truck for them is loaded | 646 of 28545 |
| Soviet group: move | Soviet group: a group joins another | 1664 of 28545 |
| Soviet group: move | Company: meets them on a Patrol | 14 of 28545 |
| Soviet group: move | Squad: loses men or Morale to them | 1136 of 28545 |
| Soviet group: move | Squad: runs | 92 of 28545 |
| Soviet group: hold a place | Platoon: attacks them | 85 of 702 |
| Soviet group: lose men or Morale | Platoon: the fight ends | 18711 of 37054 |
| Soviet group: lose men or Morale | Soviet group: retreat | 2955 of 37054 |
| Soviet group: retreat | Soviet group: wait until they are calm | 1438 of 5580 |
| Soviet group: retreat | Soviet group: leave | 3837 of 5580 |
| Soviet group: wait | Soviet group: gather again | 4737 of 6596 |
| Soviet group: one group joins another | Soviet group: their men and tanks change groups | 954 of 967 |
| Soviet group: one group joins another | Soviet group: the group with nobody left leaves | 25 of 967 |
| Soviet group: tanks go on alone | Soviet group: they change groups | 137 of 137 |
| Soviet group: surrender | Soviet group: lose their men | 92 of 92 |
| Soviet group: their tanks shell a platoon | Platoon: loses men | 1059 of 22050 |
| Soviet group: their tanks shell a platoon | Platoon: loses Morale | 15527 of 22050 |
| Soviet group: their tanks shell a platoon | Squad: loses men or Morale | 63 of 22050 |
| Soviet group: take a Strategic Point | Soviet group: gain Morale | 144 of 147 |
| Soviet group: take a Strategic Point | Branch General: the depots get a different share | 56 of 147 |
| Soviet group: take a Strategic Point | Branch General: loses a depot | 1 of 147 |
| Soviet group: take a Strategic Point | Branch General: the day ends another way | 99 of 147 |
| Soviet group: get supplies | Soviet group: run short later | 20 of 13957 |
| Soviet group: run short of rounds | Platoon: the fight ends another way | 1 of 1 |
| Branch General: the War begins | Platoon: its Morale settles | 31 of 31 |
| Branch General: the War begins | Squad: its Morale settles | 16 of 31 |
| Branch General: the War begins | Company: writes for the first time | 31 of 31 |
| Branch General: the War begins | Company: a radio breaks by itself | 26 of 31 |
| Branch General: the War begins | Platoon: its leader tells the squads | 5 of 31 |
| Branch General: the day ends | Platoon: its leader punishes a Squad Leader | 7 of 126 |
| Company: writes a Report | Company: writes again when nothing new has happened | 18639 of 42466 |
| Company: goes back | Platoon: those who ran come back to it | 121 of 368 |
| Company: goes back | Platoon: its leader tells the squads | 4 of 368 |
| Platoon: gains Morale | Platoon: goes back to its post | 2035 of 21440 |
| Platoon: loses men | Platoon: the radio or its man is lost | 220 of 17106 |
| Platoon: is attacked | Platoon: gains Morale while it holds | 496 of 8356 |
| Platoon: is attacked | Platoon: men run | 1806 of 8356 |
| Platoon: is attacked | Squad: its leader falls | 20 of 8356 |
| Platoon: is attacked | Platoon: its leader tells the squads | 11 of 8356 |
| Platoon: attacks | Soviet group: their tanks shell it | 327 of 665 |
| Platoon: a fight ends | Platoon: its Morale settles | 5403 of 8704 |
| Platoon: a fight ends | Soviet group: their Morale settles, and some are left behind | 3856 of 8704 |
| Platoon: a fight ends | Platoon: is attacked again | 810 of 8704 |
| Platoon: a fight ends | Platoon: takes a Strategic Point | 23 of 8704 |
| Platoon: a fight ends | Platoon: goes back to its post | 1287 of 8704 |
| Platoon: a fight ends | Soviet commander: sends a group against it | 122 of 8704 |
| Platoon: a fight ends | Soviet commander: calls for shells | 711 of 8704 |
| Platoon: a fight ends | Soviet commander: a truck for that group is loaded | 562 of 8704 |
| Platoon: a fight ends | Soviet group: their tanks shell someone else | 269 of 8704 |
| Platoon: surrenders | Platoon: others in the company lose Morale | 69 of 133 |
| Platoon: another leader takes over | Squad: gets another leader too | 22 of 61 |
| Squad: loses men or Morale, or recovers | Platoon: so does the platoon | 2663 of 5644 |
| Squad: its leader lies | Platoon: punishes them | 18 of 104 |
| Squad: its leader answers an Order | Platoon: punishes them | 12 of 125 |
| Company: an Order has brought it here | Soviet commander: sends a group against it | 25 of 1169 |
| Soviet commander: makes a plan | Soviet commander: sends a group to defend a place | 5 of 136 |
| Soviet group: new ones arrive | Soviet group: their Morale settles | 6771 of 6771 |
| Soviet group: new ones arrive | Company: writes that it sees them | 71 of 6771 |
| Soviet group: new ones arrive | Platoon: loses men or Morale to them | 33 of 6771 |
| Soviet group: new ones arrive | Platoon: is attacked | 14 of 6771 |
| Soviet group: new ones arrive | Soviet group: their tanks shell someone | 74 of 6771 |
| Soviet group: new ones arrive | Soviet commander: a truck for them is loaded | 202 of 6771 |
| Soviet group: move | Soviet group: move on | 21987 of 28545 |
| Soviet group: move | Soviet group: lose men, tanks or Morale to Finns near them | 215 of 28545 |
| Soviet group: move | Soviet group: their tanks go on alone | 136 of 28545 |
| Soviet group: move | Soviet group: take a Strategic Point | 138 of 28545 |
| Soviet group: move | Soviet group: their anti-tank gun is lost | 23 of 28545 |
| Soviet group: move | Platoon: loses men or Morale when they come close | 1354 of 28545 |
| Soviet group: move | Platoon: is attacked where they are | 4490 of 28545 |
| Soviet group: move | Platoon: its leader falls | 291 of 28545 |
| Soviet group: move | Squad: its leader falls | 348 of 28545 |
| Branch General: the guns fire | Soviet commander: a truck is lost | 11 of 881 |
| Company: an Order has brought it here | Soviet commander: a truck is lost | 23 of 1169 |
| Company: an Order has brought it here | Company: writes what it sees from there | 1147 of 1169 |
| Company: an Order has brought it here | Platoon: its leader tells the squads | 8 of 1169 |
| Branch General: sends an Order to a company | Company: the Order is lost | 1 of 1252 |
| Company: an Order arrives | Company: goes no further, because it is thrown back | 232 of 1169 |
| Company: goes back | Company: goes no further, because it is thrown back | 173 of 368 |
| Platoon: a fight ends | Company: goes no further, because it is thrown back | 749 of 8704 |
| Company: goes back | Platoon: takes a Strategic Point there | 2 of 368 |
| Platoon: goes back to its post | Platoon: takes a Strategic Point there | 9 of 2049 |
| Platoon: goes back to its post | Platoon: attacks | 2 of 2049 |
| Platoon: goes back to its post | Soviet commander: a truck is lost | 2 of 2049 |
| Platoon: runs | Platoon: takes a Strategic Point that is empty | 10 of 764 |
| Platoon: gets supplies | Platoon: its leader asks for more | 8 of 25 |
| Platoon: attacks | Platoon: men run | 122 of 665 |
| Platoon: is attacked | Platoon: surrenders when it is surrounded | 48 of 8356 |
| Platoon: loses men | Platoon: surrenders when it is surrounded | 203 of 17106 |
| Platoon: loses men | Platoon: goes back | 75 of 17106 |
| Platoon: loses Morale | Platoon: goes back | 85 of 51343 |
| Platoon: is attacked | Platoon: goes back | 23 of 8356 |
| Platoon: sends a squad to help another | Squad: gives men for it | 1 of 1 |
| Soviet group: lose men or Morale | Soviet group: surrender when they are surrounded | 36 of 37054 |
| Soviet group: move | Platoon: attacks them where they are | 158 of 28545 |
| Soviet group: get supplies | Soviet group: have enough again | 1 of 13957 |
| Soviet group: tanks go on alone | Soviet group: they take a Strategic Point | 1 of 137 |
| Soviet group: tanks go on alone | Soviet group: their anti-tank gun is lost | 1 of 137 |
| Branch General: the War begins | Platoon: a radio breaks by itself | 13 of 31 |
| Platoon: another leader takes over | Platoon: the next one takes over from them | 2 of 61 |
| Soviet group: move | Platoon: men leave their line when they are too close | 309 of 28545 |
| Platoon: a fight ends | Platoon: its leader tells the squads | 3 of 8704 |
| Soviet group: move | Platoon: its anti-tank gun is lost | 11 of 28545 |
| Platoon: a fight ends | Soviet commander: a truck is lost to those who fought | 1 of 8704 |
| Platoon: new men fill it again | Platoon: takes a Strategic Point that is empty | 2 of 2385 |
| Company: obeys once its commander is punished | Company: goes back | 1 of 6 |
| Company: obeys once its commander is punished | Platoon: attacks | 1 of 6 |
| Company: obeys once its commander is punished | Company: goes no further, because it is thrown back | 1 of 6 |
| Soviet group: tanks go on alone | Branch General: a truck is lost | 3 of 137 |
| Soviet group: tanks go on alone | Soviet group: they move | 123 of 137 |
| Soviet group: tanks go on alone | Soviet group: they shell someone | 130 of 137 |
| Soviet group: tanks go on alone | Platoon: loses men or Morale to them | 19 of 137 |
| Soviet group: tanks go on alone | Squad: its men or Morale change | 24 of 137 |
| Soviet group: tanks go on alone | Company: writes that it sees them | 79 of 137 |
