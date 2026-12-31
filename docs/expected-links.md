# Every link between the levels

What should lead to what, and whether it has in 33 battles. The "times" say how often something came of the cause, out of how often it happened. The rules are in [causes and effects](causes.md#every-expected-link).

This file is written by `cargo test --release -p simulation --test expected -- --ignored`.

## Without effect: 46

The cause happened, but nothing came of it.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: sends an Order to a platoon | Platoon: a Runner takes it, because nothing else gets there | 0 of 98 |
| Branch General: the guns fire | Soviet group: tanks that are cut off are given up | 0 of 2163 |
| Branch General: the guns fire | Platoon: a wire is cut by its own guns | 0 of 2163 |
| Branch General: removes or executes a commander | Company: the company obeys what its commander refused | 0 of 44 |
| Branch General: reads a Report | Company: no truck gets through | 0 of 40359 |
| Company: its commander refuses | Company: the company obeys once they are punished | 0 of 28 |
| Platoon: attacks | Company: runs short of rounds | 0 of 509 |
| Platoon: attacks | Soviet group: run short of rounds | 0 of 509 |
| Platoon: is attacked | Soviet group: run short of rounds | 0 of 8044 |
| Platoon: takes a Strategic Point | Soviet commander: loses a depot | 0 of 78 |
| Platoon: a Runner takes an Order | Platoon: the Order arrives | 0 of 1 |
| Platoon: its leader tells a squad something | Platoon: the Runner falls and the Order is lost | 0 of 61 |
| Squad: runs | Squad: its leader's Standing falls | 0 of 17 |
| Branch General: the War begins | Squad: their Standing rises | 0 of 31 |
| Branch General: a day begins | Squad: their Standing rises | 0 of 96 |
| Squad: the player runs from the enemy | Squad: their Standing falls | 0 of 10 |
| Squad: the player runs from the enemy | Platoon: punishes them | 0 of 10 |
| Soviet commander: a truck is lost | Soviet group: run short | 0 of 55 |
| Squad: someone hits a man of his own side | Squad: loses men or Morale | 0 of 19 |
| Branch General: a day begins | Platoon: someone hits a man of his own side | 0 of 96 |
| Platoon: someone hits a man of his own side | Squad: loses men or Morale | 0 of 1 |
| Squad: someone hits a man of his own side | Squad: their Standing falls | 0 of 19 |
| Squad: someone hits a man of his own side | Platoon: punishes them | 0 of 19 |
| Platoon: its leader hits a man of his own side | Platoon: the squads trust them less | 0 of 1 |
| Platoon: its leader hits a man of his own side | Branch General: punishes them | 0 of 1 |
| Soviet group: take a Strategic Point | Branch General: loses a depot | 0 of 124 |
| Soviet group: take a Strategic Point | Company: no truck gets through | 0 of 124 |
| Soviet group: run short of food or winter equipment | Soviet group: are hungry or cold | 0 of 2 |
| Soviet group: run short | Soviet commander: a truck for them is loaded | 0 of 2 |
| Soviet group: get supplies | Soviet group: are less hungry or cold | 0 of 12226 |
| Soviet group: attack | Soviet group: go over into the next Sector | 0 of 27515 |
| Branch General: sends an Order to a company | Company: the Order is lost | 0 of 1108 |
| Platoon: goes back to its post | Platoon: attacks | 0 of 1913 |
| Platoon: goes back to its post | Soviet commander: a truck is lost | 0 of 1913 |
| Platoon: attacks | Platoon: goes back | 0 of 509 |
| Soviet group: lose men or Morale | Soviet group: surrender when they are surrounded | 0 of 36637 |
| Platoon: another leader takes over | Platoon: men who were away are back | 0 of 57 |
| Soviet group: move | Platoon: its anti-tank gun is lost | 0 of 27515 |
| Branch General: the War begins | Company: reaches its first place | 0 of 31 |
| Soviet group: new ones arrive | Soviet group: a group joins another | 0 of 6442 |
| Soviet group: new ones arrive | Soviet group: take a Strategic Point | 0 of 6442 |
| Branch General: the War begins | Company: uses up the food and winter equipment it began with | 0 of 31 |
| Soviet group: new ones arrive | Soviet group: use up the food and winter equipment they came with | 0 of 6442 |
| Soviet group: tanks go on alone | Soviet commander: a truck for them is loaded | 0 of 160 |
| Branch General: a day begins | Tank company: a higher Post lends them | 0 of 127 |
| Branch General: a day begins | Tank company: a higher Post wants them back | 0 of 127 |

## Never happened: 35

The cause didn't happen in any of these battles.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: loses a depot | Branch General: the trucks there are lost | 0 of 0 |
| Company: no truck gets through | Company: runs short | 0 of 0 |
| Squad: the player does a job | Squad: their Standing rises | 0 of 0 |
| Soviet commander: loses a depot | Soviet commander: the trucks there are lost | 0 of 0 |
| Soviet group: run short of rounds | Platoon: the fight ends another way | 0 of 0 |
| Soviet group: are still hungry or cold | Soviet group: lose men or Morale | 0 of 0 |
| Soviet group: are fed and warm again | Soviet group: gain Morale | 0 of 0 |
| Soviet group: come from the next Sector | Soviet group: there are more men here | 0 of 0 |
| Platoon: its leader answers an Order | Branch General: punishes them | 0 of 0 |
| Company: obeys once its commander is punished | Company: goes back | 0 of 0 |
| Company: obeys once its commander is punished | Platoon: attacks | 0 of 0 |
| Company: obeys once its commander is punished | Company: reaches the place | 0 of 0 |
| Company: obeys once its commander is punished | Platoon: is attacked where it was sent | 0 of 0 |
| Company: obeys once its commander is punished | Platoon: takes a Strategic Point | 0 of 0 |
| Company: obeys once its commander is punished | Platoon: its leader tells the squads | 0 of 0 |
| Company: obeys once its commander is punished | Company: passes it on to the player's platoon | 0 of 0 |
| Company: obeys once its commander is punished | Company: writes what it sees from there | 0 of 0 |
| Company: obeys once its commander is punished | Company: goes no further, because it is thrown back | 0 of 0 |
| Company: obeys once its commander is punished | Soviet commander: sends a group against it | 0 of 0 |
| Company: obeys once its commander is punished | Soviet commander: a truck is lost | 0 of 0 |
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

## Working: 360

Something came of it at least once.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: sends an Order to a company | Company: the Order arrives | 984 of 1108 |
| Branch General: sends an Order to a company | Company: a Runner takes it, because nothing else gets there | 73 of 1108 |
| Branch General: sends an Order to a platoon | Platoon: the Order arrives | 95 of 98 |
| Branch General: calls for shells | Branch General: the guns fire | 781 of 781 |
| Branch General: the guns fire | Soviet group: lose men | 1504 of 2163 |
| Branch General: the guns fire | Soviet group: lose Morale | 1916 of 2163 |
| Branch General: the guns fire | Platoon: loses men or Morale to its own guns | 3 of 2163 |
| Branch General: the guns fire | Squad: loses men or Morale to its own guns | 2 of 2163 |
| Branch General: the guns fire | Branch General: a truck with new shells is loaded | 133 of 2163 |
| Branch General: the guns get shells | Branch General: the guns fire | 137 of 625 |
| Branch General: sends engineers | Company: the engineers arrive | 258 of 307 |
| Branch General: sends engineers | Platoon: the engineers arrive | 46 of 307 |
| Branch General: sends a radio or its man | Company: the radio works again | 534 of 563 |
| Branch General: sends a radio or its man | Platoon: the radio works again | 20 of 563 |
| Branch General: sends the reserve | Platoon: new men arrive | 11 of 14 |
| Branch General: gives a company priority | Branch General: a truck for it is loaded | 50 of 58 |
| Branch General: removes or executes a commander | Company: every commander is more afraid | 30 of 44 |
| Branch General: removes or executes a commander | Company: commanders trust the Branch General less | 12 of 44 |
| Branch General: removes or executes a commander | Company: a Replacement takes over | 36 of 44 |
| Branch General: executes a commander who did nothing wrong | Branch General: their own Standing falls | 4 of 6 |
| Branch General: reads a Report | Branch General: sends an Order | 634 of 40359 |
| Branch General: reads of enemies | Branch General: calls for shells | 772 of 12942 |
| Branch General: reads that a wire is cut | Branch General: sends engineers | 299 of 337 |
| Branch General: reads that a radio is lost | Branch General: sends a radio or its man | 555 of 668 |
| Branch General: reads that a company runs short | Branch General: gives it priority | 29 of 67 |
| Branch General: reads that a platoon needs help | Branch General: sends the reserve | 14 of 551 |
| Branch General: reads a Report | Branch General: a truck for that company is loaded | 1739 of 40359 |
| Branch General: reads a Report | Branch General: finds out that it was a lie | 5 of 40359 |
| Branch General: finds out about a lie | Platoon: its leader's Standing falls | 1 of 5 |
| Branch General: the day ends | Branch General: their Standing changes | 99 of 116 |
| Branch General: the day ends | Company: its commander's Trust changes | 96 of 116 |
| Branch General: the day ends | Company: its commander's Standing changes | 96 of 116 |
| Branch General: the day ends | Platoon: its leader's Standing changes | 9 of 116 |
| Branch General: the day ends | Squad: its leader's Standing changes | 10 of 116 |
| Branch General: the day ends | Branch General: a side wins | 17 of 116 |
| Branch General: the day ends | Branch General: the next day begins | 96 of 116 |
| Branch General: a side wins | Branch General: their Standing changes | 17 of 17 |
| Branch General: a day begins | Branch General: the depots are filled | 96 of 96 |
| Branch General: a day begins | Branch General: sends the day's Orders | 94 of 96 |
| Branch General: a day begins | Branch General: resets who has priority | 16 of 96 |
| Branch General: a day begins | Branch General: the day ends | 79 of 96 |
| Branch General: a day begins | Soviet commander: makes a plan | 96 of 96 |
| Branch General: a day begins | Platoon: its men trust their leader differently | 8 of 96 |
| Branch General: a day begins | Company: a radio breaks by itself | 78 of 96 |
| Branch General: a day begins | Platoon: a radio breaks by itself | 8 of 96 |
| Branch General: the depots are filled | Branch General: a truck is loaded | 79 of 96 |
| Branch General: a truck is loaded | Company: gets supplies | 1960 of 2665 |
| Branch General: a truck is loaded | Branch General: the guns get shells | 625 of 2665 |
| Branch General: a truck is loaded | Branch General: the truck is lost | 44 of 2665 |
| Branch General: a truck is lost | Company: runs short | 3 of 53 |
| Branch General: the War begins | Soviet commander: makes a plan | 31 of 31 |
| Branch General: the War begins | Branch General: sends the first Orders | 20 of 31 |
| Company: an Order arrives | Company: reaches the place | 638 of 1042 |
| Company: an Order arrives | Company: its commander refuses | 28 of 1042 |
| Company: an Order arrives | Company: goes back | 222 of 1042 |
| Company: an Order arrives | Company: confirms it | 1020 of 1042 |
| Company: an Order for a Patrol arrives | Company: sends a Patrol | 74 of 79 |
| Company: an Order arrives | Platoon: attacks | 100 of 1042 |
| Company: an Order arrives | Platoon: is attacked where it was sent | 394 of 1042 |
| Company: an Order arrives | Platoon: takes a Strategic Point | 44 of 1042 |
| Company: an Order arrives | Company: passes it on to the player's platoon | 13 of 1042 |
| Company: passes on an Order | Platoon: the Order arrives | 18 of 20 |
| Company: passes on an Order | Platoon: a Runner takes it, because nothing else gets there | 1 of 20 |
| Company: a Runner takes an Order | Company: the Order arrives | 58 of 73 |
| Company: a Runner takes an Order | Company: the Order is lost | 13 of 73 |
| Company: its commander refuses | Company: the commander's Standing falls | 16 of 28 |
| Company: its commander lies | Company: the commander's Standing falls | 374 of 1309 |
| Company: goes back without an Order | Company: the commander's Standing falls | 169 of 267 |
| Company: its commander's Standing falls | Branch General: removes them | 30 of 191 |
| Company: goes back | Company: writes about it | 267 of 307 |
| Company: goes back | Company: reaches the place | 149 of 307 |
| Company: goes back | Platoon: is attacked where it went | 155 of 307 |
| Company: goes back | Company: tells the player's platoon to go back | 7 of 307 |
| Company: reaches a place | Company: writes about it | 790 of 790 |
| Company: writes a Report | Branch General: reads it | 39422 of 40299 |
| Company: writes a Report | Company: the Report is lost | 681 of 40299 |
| Company: sends a Runner with a Report | Platoon: loses a man for it | 374 of 40299 |
| Company: its commander trusts the Branch General less | Company: refuses an Order | 36 of 300 |
| Company: its commander's Trust changes | Platoon: its Morale at rest changes | 695 of 821 |
| Company: its commander is more afraid | Company: lies in a Report | 78 of 270 |
| Company: its commander is more afraid | Platoon: men run later, but more at once | 161 of 270 |
| Company: a wire is cut | Company: its Reports go by Runner | 266 of 320 |
| Company: a wire is cut | Company: its Orders come by Runner | 6 of 320 |
| Company: a wire is cut | Company: it is mended | 231 of 320 |
| Company: its radio is lost | Company: its Reports go by Runner | 600 of 685 |
| Company: its radio is lost | Company: its Orders come by Runner | 42 of 685 |
| Company: its radio is lost | Company: it works again | 116 of 685 |
| Company: engineers arrive | Company: the wire is mended | 172 of 258 |
| Company: engineers arrive | Company: a bunker is rebuilt | 71 of 258 |
| Company: engineers arrive | Company: they go back once nothing is left to repair | 239 of 258 |
| Company: a bunker is rebuilt | Company: the engineers go back | 51 of 234 |
| Company: the wire is mended | Company: the engineers go back | 108 of 231 |
| Company: sends a Patrol | Company: writes what it saw | 74 of 74 |
| Company: sends a Patrol | Company: raids Soviets who rest | 7 of 74 |
| Company: sends a Patrol | Company: the Patrol is caught | 8 of 74 |
| Company: sends a Patrol | Platoon: gives men for it, and gets them back | 74 of 74 |
| Company: its Patrol raids Soviets | Soviet group: lose men | 7 of 7 |
| Company: its Patrol raids Soviets | Soviet group: lose Morale | 7 of 7 |
| Company: its Patrol raids Soviets | Company: the Patrol is caught | 4 of 7 |
| Company: its Patrol raids Soviets or is caught | Company: writes about it | 17 of 17 |
| Company: its Patrol raids Soviets or is caught | Platoon: gets back those who are left | 14 of 17 |
| Company: gets supplies | Platoon: gets new men | 992 of 1965 |
| Company: gets supplies | Platoon: the player's platoon gets new men | 8 of 1965 |
| Company: gets supplies | Company: has enough again | 40 of 1965 |
| Company: gets supplies | Company: runs short later | 40 of 1965 |
| Company: gets supplies | Company: is less hungry or cold | 6 of 1965 |
| Company: runs short | Company: asks for supplies | 50 of 84 |
| Company: runs short of food or winter equipment | Company: is hungry or cold | 10 of 80 |
| Company: runs short of rounds | Platoon: its fight ends another way | 3 of 4 |
| Company: runs short | Company: has enough again | 72 of 84 |
| Company: is hungry or cold | Platoon: loses Morale | 31 of 35 |
| Company: is still hungry or cold | Platoon: men fall sick | 14 of 62 |
| Company: is fed and warm again | Platoon: gains Morale | 29 of 30 |
| Platoon: is attacked | Platoon: loses men | 6478 of 8044 |
| Platoon: is attacked | Platoon: loses Morale | 6239 of 8044 |
| Platoon: is attacked | Soviet group: lose men | 6623 of 8044 |
| Platoon: is attacked | Soviet group: lose tanks | 1056 of 8044 |
| Platoon: is attacked | Soviet group: lose Morale | 6566 of 8044 |
| Platoon: is attacked | Squad: loses men or Morale | 91 of 8044 |
| Platoon: is attacked | Squad: runs | 11 of 8044 |
| Platoon: is attacked | Platoon: a bunker is lost | 808 of 8044 |
| Platoon: is attacked | Company: a wire is cut | 320 of 8044 |
| Platoon: is attacked | Platoon: its own wire is cut | 16 of 8044 |
| Platoon: is attacked | Platoon: its radio is lost | 12 of 8044 |
| Platoon: is attacked | Platoon: its leader falls | 19 of 8044 |
| Platoon: is attacked | Company: runs short of rounds | 36 of 8044 |
| Platoon: is attacked | Platoon: the fight ends | 7310 of 8044 |
| Platoon: is attacked | Soviet group: their tanks shell it | 4630 of 8044 |
| Platoon: attacks | Soviet group: lose men or Morale | 397 of 509 |
| Platoon: attacks | Platoon: loses men or Morale | 484 of 509 |
| Platoon: attacks | Platoon: the fight ends | 490 of 509 |
| Platoon: loses men | Platoon: men run | 5832 of 15721 |
| Platoon: loses Morale | Platoon: men run | 13852 of 52052 |
| Platoon: loses Morale | Platoon: surrenders when it is surrounded | 261 of 52052 |
| Platoon: loses men | Company: goes back without an Order | 2860 of 15721 |
| Platoon: loses men | Company: its commander's Trust changes | 2422 of 15721 |
| Platoon: loses men | Company: writes how many | 9056 of 15721 |
| Platoon: loses men | Company: the radio or its man is lost | 3543 of 15721 |
| Platoon: loses men | Branch General: the day ends worse | 4216 of 15721 |
| Platoon: men run | Platoon: fewer are left to fight | 2612 of 3397 |
| Platoon: runs | Platoon: others in the company lose Morale | 613 of 738 |
| Platoon: runs | Platoon: the rest of the company runs | 56 of 738 |
| Platoon: runs | Company: writes about it | 729 of 738 |
| Platoon: runs | Platoon: goes back to its post when it is calm | 631 of 738 |
| Platoon: surrenders | Company: writes about it | 97 of 104 |
| Platoon: surrenders | Platoon: loses its men | 62 of 104 |
| Platoon: beats off an attack | Platoon: gains Morale | 4172 of 4179 |
| Platoon: beats off an attack | Soviet group: retreat | 4048 of 4179 |
| Platoon: beats off an attack | Soviet group: surrender when they are surrounded | 87 of 4179 |
| Platoon: beats off an attack | Soviet group: their tanks go on alone | 25 of 4179 |
| Platoon: beats off an attack | Soviet commander: plans something else | 1081 of 4179 |
| Platoon: a fight ends | Company: writes about it | 5423 of 8191 |
| Platoon: loses its position | Platoon: loses Morale | 643 of 2076 |
| Platoon: loses its position | Soviet group: gain Morale | 2065 of 2076 |
| Platoon: loses its position | Platoon: surrenders when it is surrounded | 60 of 2076 |
| Platoon: loses its position | Platoon: goes back to its post later | 956 of 2076 |
| Platoon: strikes back at once | Platoon: the second fight ends | 390 of 414 |
| Platoon: goes back to its post | Platoon: is attacked there | 277 of 1913 |
| Platoon: loses a bunker | Platoon: the fight ends | 1035 of 1114 |
| Platoon: its anti-tank gun fires | Soviet group: lose tanks | 168 of 319 |
| Platoon: its anti-tank gun fires | Soviet group: lose men or Morale | 223 of 319 |
| Platoon: its anti-tank gun fires | Platoon: tanks destroy the gun | 23 of 319 |
| Platoon: takes a Strategic Point | Platoon: gains Morale | 78 of 78 |
| Platoon: takes a Strategic Point | Branch General: the depots get a different share | 40 of 78 |
| Platoon: takes a Strategic Point | Branch General: the day ends another way | 50 of 78 |
| Platoon: an Order arrives | Platoon: its leader tells the squads | 9 of 113 |
| Platoon: an Order arrives | Platoon: writes back | 99 of 113 |
| Platoon: an Order arrives | Platoon: goes back | 4 of 113 |
| Platoon: a Runner takes an Order | Platoon: the Order is lost | 1 of 1 |
| Platoon: writes a Report | Branch General: reads it | 932 of 991 |
| Platoon: writes a Report | Platoon: the Report is lost | 9 of 991 |
| Platoon: its leader lies | Platoon: the leader's Standing falls | 12 of 165 |
| Platoon: its leader's Standing falls | Branch General: punishes them | 1 of 3 |
| Platoon: its leader commands a squad | Squad: does it | 601 of 1540 |
| Platoon: its leader commands a squad | Squad: refuses | 437 of 1540 |
| Platoon: its leader praises or blames a squad | Platoon: the squads trust them differently | 57 of 322 |
| Platoon: the squads trust their leader less | Squad: refuses | 29 of 54 |
| Platoon: the squads trust their leader differently | Squad: its Morale changes | 60 of 65 |
| Platoon: its leader tells a squad something | Squad: the Order arrives | 18 of 61 |
| Platoon: sends a squad more men | Squad: gets them | 1 of 1 |
| Platoon: reads a squad's Report | Platoon: sends it more men | 1 of 605 |
| Platoon: its wire is cut | Platoon: its messages go by Runner | 36 of 66 |
| Platoon: its wire is cut | Platoon: it is mended | 46 of 66 |
| Platoon: its radio is lost | Platoon: its messages go by Runner | 30 of 38 |
| Platoon: its radio is lost | Platoon: it works again | 21 of 38 |
| Platoon: engineers arrive | Platoon: the wire is mended | 46 of 46 |
| Platoon: engineers arrive | Platoon: they go back once it is mended | 46 of 46 |
| Platoon: its leader falls | Platoon: a sergeant takes over | 16 of 34 |
| Platoon: its leader falls | Platoon: the player becomes another leader | 18 of 34 |
| Platoon: new men arrive | Platoon: there are more of them | 13 of 14 |
| Platoon: new men arrive | Squad: gets some of them | 13 of 14 |
| Platoon: goes back | Platoon: writes about it | 14 of 16 |
| Squad: loses men | Platoon: loses them too | 423 of 424 |
| Squad: loses Morale | Platoon: loses Morale too | 1098 of 3153 |
| Squad: loses men or Morale | Squad: runs | 115 of 5499 |
| Squad: loses men or Morale | Platoon: goes back | 12 of 5499 |
| Squad: loses men or Morale | Platoon: writes about it | 161 of 5499 |
| Squad: runs | Platoon: fewer are left to fight | 16 of 17 |
| Squad: an Order arrives | Squad: its leader answers | 5 of 18 |
| Squad: its leader answers | Squad: their Standing changes | 57 of 120 |
| Squad: its leader writes a Report | Platoon: its leader reads it | 605 of 607 |
| Squad: its leader writes a Report | Squad: the Report is lost | 2 of 607 |
| Squad: its leader lies | Squad: their Standing falls | 8 of 82 |
| Squad: its leader's Standing falls | Platoon: punishes them | 3 of 4 |
| Squad: its leader falls | Squad: the player becomes another leader | 48 of 68 |
| Squad: its leader falls | Platoon: the player becomes the leader of a squad elsewhere | 20 of 68 |
| Squad: the player takes over there | Platoon: the player goes on in another platoon | 2 of 77 |
| Branch General: the War begins | Squad: its leader sends the player on a job | 3 of 31 |
| Branch General: a day begins | Squad: its leader sends the player on a job | 3 of 96 |
| Squad: the player lets a job be | Squad: their Standing falls | 7 of 124 |
| Squad: the player lets a job be | Platoon: punishes them | 24 of 124 |
| Squad: the player leaves the squad | Squad: their Standing falls | 17 of 258 |
| Squad: the player leaves the squad | Platoon: punishes them | 24 of 258 |
| Soviet commander: makes a plan | Soviet group: new ones arrive | 127 of 127 |
| Soviet commander: makes a plan | Soviet group: move | 96 of 127 |
| Soviet commander: makes a plan | Soviet commander: their guns fire | 32 of 127 |
| Soviet commander: makes a plan | Soviet commander: a truck with shells is loaded | 79 of 127 |
| Soviet commander: sends a group to defend a place | Soviet group: go there | 99 of 101 |
| Soviet commander: the guns get shells | Soviet commander: the guns fire | 32 of 581 |
| Soviet commander: the guns fire | Platoon: a wire is cut | 66 of 241 |
| Soviet commander: the guns fire | Squad: loses men or Morale | 74 of 241 |
| Soviet commander: the guns fire | Squad: its leader falls | 3 of 241 |
| Soviet commander: the guns fire | Platoon: its leader falls | 3 of 241 |
| Soviet commander: a truck is loaded | Soviet group: get supplies | 919 of 1686 |
| Soviet commander: a truck is loaded | Soviet commander: the guns get shells | 580 of 1686 |
| Soviet commander: a truck is loaded | Soviet commander: the truck is lost | 47 of 1686 |
| Soviet group: new ones arrive | Soviet group: there are more men | 6442 of 6442 |
| Soviet group: new ones arrive | Soviet group: there are more tanks | 1909 of 6442 |
| Soviet group: new ones arrive | Soviet group: gather for an attack | 1426 of 6442 |
| Soviet group: gather | Soviet group: set out to attack | 5212 of 5728 |
| Soviet group: move | Company: writes that it sees them | 4412 of 27515 |
| Soviet group: attack | Platoon: is attacked | 4265 of 5300 |
| Soviet group: attack | Soviet group: take a Strategic Point | 77 of 5300 |
| Soviet group: move | Branch General: a truck is lost | 32 of 27515 |
| Soviet group: attack | Soviet group: hold what they took | 478 of 5300 |
| Soviet group: move | Platoon: its anti-tank gun fires | 310 of 27515 |
| Soviet group: move | Soviet group: their tanks shell someone | 2730 of 27515 |
| Soviet group: move | Soviet commander: a truck for them is loaded | 578 of 27515 |
| Soviet group: move | Soviet group: a group joins another | 1333 of 27515 |
| Soviet group: move | Company: meets them on a Patrol | 9 of 27515 |
| Soviet group: move | Squad: loses men or Morale to them | 1044 of 27515 |
| Soviet group: move | Squad: runs | 79 of 27515 |
| Soviet group: hold a place | Platoon: attacks them | 52 of 626 |
| Soviet group: lose men or Morale | Platoon: the fight ends | 17407 of 36637 |
| Soviet group: lose men or Morale | Soviet group: retreat | 4201 of 36637 |
| Soviet group: retreat | Soviet group: wait until they are calm | 1513 of 5702 |
| Soviet group: retreat | Soviet group: leave | 3899 of 5702 |
| Soviet group: wait | Soviet group: gather again | 4302 of 6241 |
| Soviet group: move | Soviet group: those who are left wait behind the front | 3353 of 27515 |
| Soviet commander: makes a plan | Soviet group: those who went back wait behind the front | 96 of 127 |
| Platoon: is attacked | Squad: someone hits a man of his own side | 9 of 8044 |
| Branch General: a day begins | Squad: someone hits a man of his own side | 2 of 96 |
| Branch General: the War begins | Squad: someone hits a man of his own side | 4 of 31 |
| Squad: someone hits a man of his own side | Platoon: loses men or Morale | 9 of 19 |
| Platoon: is attacked | Platoon: someone hits a man of his own side | 1 of 8044 |
| Branch General: the War begins | Platoon: someone hits a man of his own side | 1 of 31 |
| Platoon: someone hits a man of his own side | Platoon: loses men or Morale | 1 of 1 |
| Platoon: is attacked | Squad: its leader tells them to fire | 16 of 8044 |
| Soviet group: move | Squad: its leader tells them to fire | 108 of 27515 |
| Soviet group: one group joins another | Soviet group: their men and tanks change groups | 750 of 753 |
| Soviet group: one group joins another | Soviet group: the group with nobody left leaves | 11 of 753 |
| Soviet group: tanks go on alone | Soviet group: they change groups | 160 of 160 |
| Soviet group: surrender | Soviet group: lose their men | 87 of 87 |
| Soviet group: their tanks shell a platoon | Platoon: loses men | 1016 of 22501 |
| Soviet group: their tanks shell a platoon | Platoon: loses Morale | 15885 of 22501 |
| Soviet group: their tanks shell a platoon | Squad: loses men or Morale | 71 of 22501 |
| Soviet group: take a Strategic Point | Soviet group: gain Morale | 121 of 124 |
| Soviet group: take a Strategic Point | Branch General: the depots get a different share | 46 of 124 |
| Soviet group: take a Strategic Point | Branch General: the day ends another way | 83 of 124 |
| Soviet group: take a Strategic Point | Platoon: takes it back | 73 of 124 |
| Platoon: takes a Strategic Point | Soviet group: take it back | 50 of 78 |
| Soviet group: get supplies | Soviet group: run short later | 1 of 12226 |
| Branch General: the War begins | Platoon: its Morale settles | 31 of 31 |
| Branch General: the War begins | Squad: its Morale settles | 16 of 31 |
| Branch General: the War begins | Company: writes for the first time | 31 of 31 |
| Branch General: the War begins | Company: a radio breaks by itself | 26 of 31 |
| Branch General: the War begins | Platoon: its leader tells the squads | 9 of 31 |
| Branch General: the day ends | Branch General: punishes a Platoon Leader | 3 of 116 |
| Branch General: the day ends | Platoon: its leader punishes a Squad Leader | 6 of 116 |
| Company: writes a Report | Company: writes again when nothing new has happened | 17521 of 40299 |
| Company: goes back | Platoon: those who ran come back to it | 104 of 307 |
| Company: goes back | Platoon: its leader tells the squads | 2 of 307 |
| Platoon: gains Morale | Platoon: goes back to its post | 1909 of 20420 |
| Platoon: loses men | Platoon: the radio or its man is lost | 234 of 15721 |
| Platoon: is attacked | Platoon: gains Morale while it holds | 475 of 8044 |
| Platoon: is attacked | Platoon: men run | 1712 of 8044 |
| Platoon: is attacked | Squad: its leader falls | 22 of 8044 |
| Platoon: is attacked | Platoon: its leader tells the squads | 4 of 8044 |
| Platoon: attacks | Soviet group: their tanks shell it | 296 of 509 |
| Platoon: a fight ends | Platoon: its Morale settles | 5201 of 8191 |
| Platoon: a fight ends | Soviet group: their Morale settles, and some are left behind | 3385 of 8191 |
| Platoon: a fight ends | Platoon: is attacked again | 748 of 8191 |
| Platoon: a fight ends | Platoon: takes a Strategic Point | 15 of 8191 |
| Platoon: a fight ends | Platoon: goes back to its post | 1180 of 8191 |
| Platoon: a fight ends | Soviet commander: sends a group against it | 76 of 8191 |
| Platoon: a fight ends | Soviet commander: calls for shells | 754 of 8191 |
| Platoon: a fight ends | Soviet commander: a truck for that group is loaded | 615 of 8191 |
| Platoon: a fight ends | Soviet group: their tanks shell someone else | 216 of 8191 |
| Platoon: surrenders | Platoon: others in the company lose Morale | 49 of 104 |
| Platoon: another leader takes over | Squad: gets another leader too | 20 of 57 |
| Squad: loses men or Morale, or recovers | Platoon: so does the platoon | 2538 of 5499 |
| Platoon: its leader lies | Branch General: punishes them | 24 of 165 |
| Squad: its leader lies | Platoon: punishes them | 17 of 82 |
| Squad: its leader answers an Order | Platoon: punishes them | 7 of 120 |
| Company: an Order has brought it here | Soviet commander: sends a group against it | 23 of 1042 |
| Soviet commander: makes a plan | Soviet commander: sends a group to defend a place | 5 of 127 |
| Soviet group: new ones arrive | Soviet group: their Morale settles | 6442 of 6442 |
| Soviet group: new ones arrive | Company: writes that it sees them | 62 of 6442 |
| Soviet group: new ones arrive | Platoon: loses men or Morale to them | 38 of 6442 |
| Soviet group: new ones arrive | Platoon: is attacked | 1 of 6442 |
| Soviet group: new ones arrive | Soviet group: their tanks shell someone | 66 of 6442 |
| Soviet group: new ones arrive | Soviet commander: a truck for them is loaded | 201 of 6442 |
| Soviet group: move | Soviet group: move on | 21301 of 27515 |
| Soviet group: move | Soviet group: lose men, tanks or Morale to Finns near them | 209 of 27515 |
| Soviet group: move | Soviet group: their tanks go on alone | 158 of 27515 |
| Soviet group: move | Soviet group: take a Strategic Point | 113 of 27515 |
| Soviet group: move | Soviet group: their anti-tank gun is lost | 31 of 27515 |
| Soviet group: move | Platoon: loses men or Morale when they come close | 1245 of 27515 |
| Soviet group: move | Platoon: is attacked where they are | 4402 of 27515 |
| Soviet group: move | Platoon: its leader falls | 198 of 27515 |
| Soviet group: move | Squad: its leader falls | 333 of 27515 |
| Branch General: the guns fire | Soviet commander: a truck is lost | 6 of 2163 |
| Company: an Order has brought it here | Soviet commander: a truck is lost | 15 of 1042 |
| Company: an Order has brought it here | Company: writes what it sees from there | 1022 of 1042 |
| Company: an Order has brought it here | Platoon: its leader tells the squads | 10 of 1042 |
| Company: an Order arrives | Company: goes no further, because it is thrown back | 184 of 1042 |
| Company: goes back | Company: goes no further, because it is thrown back | 147 of 307 |
| Platoon: a fight ends | Company: goes no further, because it is thrown back | 616 of 8191 |
| Company: goes back | Platoon: takes a Strategic Point there | 5 of 307 |
| Platoon: goes back to its post | Platoon: takes a Strategic Point there | 12 of 1913 |
| Company: goes back | Soviet commander: a truck is lost | 2 of 307 |
| Platoon: runs | Platoon: takes a Strategic Point that is empty | 11 of 738 |
| Platoon: gets supplies | Platoon: its leader asks for more | 4 of 14 |
| Platoon: attacks | Platoon: men run | 105 of 509 |
| Platoon: is attacked | Platoon: surrenders when it is surrounded | 42 of 8044 |
| Platoon: loses men | Platoon: surrenders when it is surrounded | 163 of 15721 |
| Platoon: loses men | Platoon: goes back | 57 of 15721 |
| Platoon: loses Morale | Platoon: goes back | 64 of 52052 |
| Platoon: is attacked | Platoon: goes back | 14 of 8044 |
| Platoon: sends a squad to help another | Squad: gives men for it | 1 of 1 |
| Soviet group: move | Platoon: attacks them where they are | 115 of 27515 |
| Soviet group: get supplies | Soviet group: have enough again | 1 of 12226 |
| Soviet group: tanks go on alone | Soviet group: they take a Strategic Point | 1 of 160 |
| Soviet group: tanks go on alone | Soviet group: their anti-tank gun is lost | 1 of 160 |
| Branch General: the War begins | Platoon: a radio breaks by itself | 13 of 31 |
| Platoon: another leader takes over | Platoon: the next one takes over from them | 1 of 57 |
| Soviet group: move | Platoon: men leave their line when they are too close | 277 of 27515 |
| Platoon: a fight ends | Platoon: its leader tells the squads | 3 of 8191 |
| Platoon: a fight ends | Soviet commander: a truck is lost to those who fought | 12 of 8191 |
| Platoon: runs | Platoon: its leader tells the squads | 1 of 738 |
| Platoon: new men fill it again | Platoon: takes a Strategic Point that is empty | 8 of 2298 |
| Soviet group: tanks go on alone | Branch General: a truck is lost | 2 of 160 |
| Soviet group: tanks go on alone | Soviet group: they move | 149 of 160 |
| Soviet group: tanks go on alone | Soviet group: they shell someone | 149 of 160 |
| Soviet group: tanks go on alone | Platoon: loses men or Morale to them | 20 of 160 |
| Soviet group: tanks go on alone | Squad: its men or Morale change | 24 of 160 |
| Soviet group: tanks go on alone | Platoon: its leader falls | 3 of 160 |
| Soviet group: tanks go on alone | Squad: its leader falls | 4 of 160 |
| Soviet group: tanks go on alone | Platoon: its anti-tank gun fires | 1 of 160 |
| Soviet group: tanks go on alone | Company: writes that it sees them | 82 of 160 |
