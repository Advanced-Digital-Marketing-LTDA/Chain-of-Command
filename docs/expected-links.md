# Every link between the levels

What should lead to what, and whether it has in 33 battles. The "times" say how often something came of the cause, out of how often it happened. The rules are in [causes and effects](causes.md#every-expected-link).

This file is written by `cargo test --release -p simulation --test expected -- --ignored`.

## Without effect: 64

The cause happened, but nothing came of it.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: the guns fire | Soviet group: tanks that are cut off are given up | 0 of 2116 |
| Branch General: the guns fire | Squad: loses men or Morale to its own guns | 0 of 2116 |
| Branch General: the guns fire | Platoon: a wire is cut by its own guns | 0 of 2116 |
| Branch General: finds out about a lie | Platoon: its leader's Standing falls | 0 of 4 |
| Company: no truck gets through | Company: runs short | 0 of 1 |
| Platoon: is attacked | Company: runs short of rounds | 0 of 10454 |
| Platoon: attacks | Company: runs short of rounds | 0 of 704 |
| Platoon: attacks | Soviet group: run short of rounds | 0 of 704 |
| Platoon: is attacked | Soviet group: run short of rounds | 0 of 10454 |
| Platoon: a Runner takes an Order | Platoon: the Order is lost | 0 of 5 |
| Platoon: its leader lies | Platoon: the leader's Standing falls | 0 of 195 |
| Platoon: its leader's Standing falls | Branch General: punishes them | 0 of 1 |
| Platoon: reads a squad's Report | Platoon: sends it more men | 0 of 568 |
| Squad: runs | Squad: its leader's Standing falls | 0 of 50 |
| Branch General: the War begins | Squad: their Standing rises | 0 of 43 |
| Squad: the player lets a job be | Squad: their Standing falls | 0 of 72 |
| Squad: the player leaves the squad | Squad: their Standing falls | 0 of 179 |
| Squad: the player runs from the enemy | Squad: their Standing falls | 0 of 14 |
| Squad: the player runs from the enemy | Platoon: punishes them | 0 of 14 |
| Soviet commander: the guns fire | Platoon: its leader falls | 0 of 209 |
| Squad: someone hits a man of his own side | Squad: loses men or Morale | 0 of 21 |
| Branch General: the War begins | Platoon: someone hits a man of his own side | 0 of 43 |
| Platoon: someone hits a man of his own side | Squad: loses men or Morale | 0 of 2 |
| Squad: someone hits a man of his own side | Squad: their Standing falls | 0 of 21 |
| Squad: someone hits a man of his own side | Platoon: punishes them | 0 of 21 |
| Platoon: its leader hits a man of his own side | Platoon: the squads trust them less | 0 of 2 |
| Platoon: its leader hits a man of his own side | Branch General: punishes them | 0 of 2 |
| Soviet group: take a Strategic Point | Company: no truck gets through | 0 of 144 |
| Soviet group: run short of food or winter equipment | Soviet group: are hungry or cold | 0 of 202 |
| Soviet group: get supplies | Soviet group: are less hungry or cold | 0 of 35871 |
| Company: an Order has brought it here | Soviet group: a group from the next Sector joins in | 0 of 1058 |
| Company: obeys once its commander is punished | Soviet group: a group from the next Sector joins in | 0 of 1 |
| Branch General: sends an Order to a company | Company: the Order is lost | 0 of 1135 |
| Platoon: another leader takes over | Platoon: the next one takes over from them | 0 of 73 |
| Platoon: another leader takes over | Platoon: men who were away are back | 0 of 73 |
| Platoon: a fight ends | Platoon: its leader's Standing changes | 0 of 10613 |
| Platoon: a fight ends | Squad: its leader's Standing changes | 0 of 10613 |
| Soviet group: move | Platoon: its anti-tank gun is lost | 0 of 31125 |
| Soviet group: new ones arrive | Soviet group: take a Strategic Point | 0 of 7474 |
| Platoon: runs | Platoon: its leader tells the squads | 0 of 575 |
| Company: obeys once its commander is punished | Company: goes back | 0 of 1 |
| Company: obeys once its commander is punished | Platoon: attacks | 0 of 1 |
| Company: obeys once its commander is punished | Company: reaches the place | 0 of 1 |
| Company: obeys once its commander is punished | Platoon: is attacked where it was sent | 0 of 1 |
| Company: obeys once its commander is punished | Platoon: takes a Strategic Point | 0 of 1 |
| Company: obeys once its commander is punished | Platoon: its leader tells the squads | 0 of 1 |
| Company: obeys once its commander is punished | Company: passes it on to the player's platoon | 0 of 1 |
| Company: obeys once its commander is punished | Company: writes what it sees from there | 0 of 1 |
| Company: obeys once its commander is punished | Company: goes no further, because it is thrown back | 0 of 1 |
| Company: obeys once its commander is punished | Soviet commander: sends a group against it | 0 of 1 |
| Company: obeys once its commander is punished | Soviet commander: a truck is lost | 0 of 1 |
| Soviet group: tanks go on alone | Branch General: a truck is lost | 0 of 99 |
| Soviet group: tanks go on alone | Soviet commander: a truck for them is loaded | 0 of 99 |
| Soviet group: tanks go on alone | Soviet group: they break down | 0 of 99 |
| Soviet group: tanks go on alone | Platoon: its leader falls | 0 of 99 |
| Soviet group: tanks go on alone | Platoon: its anti-tank gun fires | 0 of 99 |
| Branch General: a day begins | Tank company: a higher Post lends them | 0 of 144 |
| Branch General: a day begins | Tank company: a higher Post wants them back | 0 of 144 |
| Branch General: a day begins | Branch General: is replaced | 0 of 101 |
| Branch General: the War begins | Branch General: the front moves to another line | 0 of 43 |
| Company: an Order arrives | Branch General: the front moves to another line | 0 of 1058 |
| Company: goes back | Branch General: the front moves to another line | 0 of 327 |
| Branch General: the War begins | Soviet commander: is told what to do | 0 of 43 |
| Soviet commander: gets men from another division | Soviet commander: makes a plan | 0 of 8 |

## Never happened: 25

The cause didn't happen in any of these battles.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Company: runs short of rounds | Platoon: its fight ends another way | 0 of 0 |
| Platoon: sends a squad more men | Squad: gets them | 0 of 0 |
| Squad: the player does a job | Squad: their Standing rises | 0 of 0 |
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

## Working: 385

Something came of it at least once.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: sends an Order to a company | Company: the Order arrives | 936 of 1135 |
| Branch General: sends an Order to a company | Company: a Runner takes it, because nothing else gets there | 156 of 1135 |
| Branch General: sends an Order to a platoon | Platoon: the Order arrives | 96 of 101 |
| Branch General: sends an Order to a platoon | Platoon: a Runner takes it, because nothing else gets there | 3 of 101 |
| Branch General: calls for shells | Branch General: the guns fire | 723 of 723 |
| Branch General: the guns fire | Soviet group: lose men | 1428 of 2116 |
| Branch General: the guns fire | Soviet group: lose Morale | 1874 of 2116 |
| Branch General: the guns fire | Platoon: loses men or Morale to its own guns | 5 of 2116 |
| Branch General: the guns fire | Branch General: a truck with new shells is loaded | 100 of 2116 |
| Branch General: the guns get shells | Branch General: the guns fire | 100 of 664 |
| Branch General: sends engineers | Company: the engineers arrive | 235 of 289 |
| Branch General: sends engineers | Platoon: the engineers arrive | 52 of 289 |
| Branch General: sends a radio or its man | Company: the radio works again | 211 of 225 |
| Branch General: sends a radio or its man | Platoon: the radio works again | 7 of 225 |
| Branch General: sends the reserve | Platoon: new men arrive | 16 of 16 |
| Branch General: gives a company priority | Branch General: a truck for it is loaded | 64 of 119 |
| Branch General: removes or executes a commander | Company: every commander is more afraid | 37 of 37 |
| Branch General: removes or executes a commander | Company: commanders trust the Branch General less | 13 of 37 |
| Branch General: removes or executes a commander | Company: a Replacement takes over | 34 of 37 |
| Branch General: removes or executes a commander | Company: the company obeys what its commander refused | 1 of 37 |
| Branch General: executes a commander who did nothing wrong | Branch General: their own Standing falls | 5 of 6 |
| Branch General: reads a Report | Branch General: sends an Order | 521 of 56577 |
| Branch General: reads of enemies | Branch General: calls for shells | 708 of 11459 |
| Branch General: reads that a wire is cut | Branch General: sends engineers | 272 of 313 |
| Branch General: reads that a radio is lost | Branch General: sends a radio or its man | 207 of 443 |
| Branch General: reads that a company runs short | Branch General: gives it priority | 79 of 209 |
| Branch General: reads that a platoon needs help | Branch General: sends the reserve | 16 of 588 |
| Branch General: reads a Report | Branch General: a truck for that company is loaded | 2187 of 56577 |
| Branch General: reads a Report | Branch General: finds out that it was a lie | 4 of 56577 |
| Branch General: reads a Report | Company: no truck gets through | 12 of 56577 |
| Branch General: the day ends | Branch General: their Standing changes | 101 of 129 |
| Branch General: the day ends | Company: its commander's Trust changes | 101 of 129 |
| Branch General: the day ends | Company: its commander's Standing changes | 101 of 129 |
| Branch General: the day ends | Platoon: its leader's Standing changes | 5 of 129 |
| Branch General: the day ends | Squad: its leader's Standing changes | 7 of 129 |
| Branch General: the day ends | Branch General: a side wins | 16 of 129 |
| Branch General: the day ends | Branch General: the next day begins | 101 of 129 |
| Branch General: a side wins | Branch General: their Standing changes | 16 of 16 |
| Branch General: a day begins | Branch General: the depots are filled | 101 of 101 |
| Branch General: a day begins | Branch General: sends the day's Orders | 88 of 101 |
| Branch General: a day begins | Branch General: resets who has priority | 14 of 101 |
| Branch General: a day begins | Branch General: the day ends | 86 of 101 |
| Branch General: a day begins | Soviet commander: makes a plan | 101 of 101 |
| Branch General: a day begins | Platoon: its men trust their leader differently | 11 of 101 |
| Branch General: the depots are filled | Branch General: a truck is loaded | 86 of 101 |
| Branch General: loses a depot | Branch General: the trucks there are lost | 2 of 2 |
| Branch General: a truck is loaded | Company: gets supplies | 2315 of 3091 |
| Branch General: a truck is loaded | Branch General: the guns get shells | 664 of 3091 |
| Branch General: a truck is loaded | Branch General: the truck is lost | 108 of 3091 |
| Branch General: a truck is lost | Company: runs short | 28 of 115 |
| Branch General: the War begins | Soviet commander: makes a plan | 43 of 43 |
| Branch General: the War begins | Branch General: sends the first Orders | 24 of 43 |
| Company: an Order arrives | Company: reaches the place | 584 of 1058 |
| Company: an Order arrives | Company: its commander refuses | 12 of 1058 |
| Company: an Order arrives | Company: goes back | 280 of 1058 |
| Company: an Order arrives | Company: confirms it | 1031 of 1058 |
| Company: an Order for a Patrol arrives | Company: sends a Patrol | 45 of 54 |
| Company: an Order arrives | Platoon: attacks | 181 of 1058 |
| Company: an Order arrives | Platoon: is attacked where it was sent | 378 of 1058 |
| Company: an Order arrives | Platoon: takes a Strategic Point | 35 of 1058 |
| Company: an Order arrives | Company: passes it on to the player's platoon | 14 of 1058 |
| Company: passes on an Order | Platoon: the Order arrives | 18 of 22 |
| Company: passes on an Order | Platoon: a Runner takes it, because nothing else gets there | 2 of 22 |
| Company: a Runner takes an Order | Company: the Order arrives | 122 of 156 |
| Company: a Runner takes an Order | Company: the Order is lost | 33 of 156 |
| Company: its commander refuses | Company: the commander's Standing falls | 10 of 12 |
| Company: its commander refuses | Company: the company obeys once they are punished | 1 of 12 |
| Company: its commander lies | Company: the commander's Standing falls | 59 of 950 |
| Company: goes back without an Order | Company: the commander's Standing falls | 181 of 237 |
| Company: its commander's Standing falls | Branch General: removes them | 16 of 161 |
| Company: goes back | Company: writes about it | 237 of 327 |
| Company: goes back | Company: reaches the place | 198 of 327 |
| Company: goes back | Platoon: is attacked where it went | 116 of 327 |
| Company: goes back | Company: tells the player's platoon to go back | 8 of 327 |
| Company: reaches a place | Company: writes about it | 943 of 943 |
| Company: writes a Report | Branch General: reads it | 55612 of 56827 |
| Company: writes a Report | Company: the Report is lost | 694 of 56827 |
| Company: sends a Runner with a Report | Platoon: loses a man for it | 378 of 56827 |
| Company: its commander trusts the Branch General less | Company: refuses an Order | 16 of 306 |
| Company: its commander's Trust changes | Platoon: its Morale at rest changes | 1094 of 1210 |
| Company: its commander is more afraid | Company: lies in a Report | 136 of 333 |
| Company: its commander is more afraid | Platoon: men run later, but more at once | 164 of 333 |
| Company: a wire is cut | Company: its Reports go by Runner | 232 of 260 |
| Company: a wire is cut | Company: its Orders come by Runner | 4 of 260 |
| Company: a wire is cut | Company: it is mended | 186 of 260 |
| Company: its radio is lost | Company: its Reports go by Runner | 300 of 369 |
| Company: its radio is lost | Company: its Orders come by Runner | 52 of 369 |
| Company: its radio is lost | Company: it works again | 139 of 369 |
| Company: engineers arrive | Company: the wire is mended | 146 of 235 |
| Company: engineers arrive | Company: a bunker is rebuilt | 71 of 235 |
| Company: engineers arrive | Company: they go back once nothing is left to repair | 226 of 235 |
| Company: a bunker is rebuilt | Company: the engineers go back | 59 of 220 |
| Company: the wire is mended | Company: the engineers go back | 80 of 186 |
| Company: sends a Patrol | Company: writes what it saw | 42 of 45 |
| Company: sends a Patrol | Company: raids Soviets who rest | 6 of 45 |
| Company: sends a Patrol | Company: the Patrol is caught | 7 of 45 |
| Company: sends a Patrol | Platoon: gives men for it, and gets them back | 45 of 45 |
| Company: its Patrol raids Soviets | Soviet group: lose men | 6 of 6 |
| Company: its Patrol raids Soviets | Soviet group: lose Morale | 6 of 6 |
| Company: its Patrol raids Soviets | Company: the Patrol is caught | 4 of 6 |
| Company: its Patrol raids Soviets or is caught | Company: writes about it | 13 of 14 |
| Company: its Patrol raids Soviets or is caught | Platoon: gets back those who are left | 10 of 14 |
| Company: gets supplies | Platoon: gets new men | 846 of 2315 |
| Company: gets supplies | Platoon: the player's platoon gets new men | 15 of 2315 |
| Company: gets supplies | Company: has enough again | 42 of 2315 |
| Company: gets supplies | Company: runs short later | 26 of 2315 |
| Company: gets supplies | Company: is less hungry or cold | 3 of 2315 |
| Company: runs short | Company: asks for supplies | 138 of 156 |
| Company: runs short of food or winter equipment | Company: is hungry or cold | 4 of 156 |
| Company: runs short | Company: has enough again | 84 of 156 |
| Company: is hungry or cold | Platoon: loses Morale | 9 of 9 |
| Company: is still hungry or cold | Platoon: men fall sick | 3 of 12 |
| Company: is fed and warm again | Platoon: gains Morale | 4 of 4 |
| Platoon: is attacked | Platoon: loses men | 5919 of 10454 |
| Platoon: is attacked | Platoon: loses Morale | 5616 of 10454 |
| Platoon: is attacked | Soviet group: lose men | 5735 of 10454 |
| Platoon: is attacked | Soviet group: lose tanks | 978 of 10454 |
| Platoon: is attacked | Soviet group: lose Morale | 5657 of 10454 |
| Platoon: is attacked | Squad: loses men or Morale | 117 of 10454 |
| Platoon: is attacked | Squad: runs | 19 of 10454 |
| Platoon: is attacked | Platoon: a bunker is lost | 636 of 10454 |
| Platoon: is attacked | Company: a wire is cut | 260 of 10454 |
| Platoon: is attacked | Platoon: its own wire is cut | 19 of 10454 |
| Platoon: is attacked | Platoon: its radio is lost | 24 of 10454 |
| Platoon: is attacked | Platoon: its leader falls | 26 of 10454 |
| Platoon: is attacked | Platoon: the fight ends | 9711 of 10454 |
| Platoon: is attacked | Soviet group: their tanks shell it | 4124 of 10454 |
| Platoon: attacks | Soviet group: lose men or Morale | 432 of 704 |
| Platoon: attacks | Platoon: loses men or Morale | 663 of 704 |
| Platoon: attacks | Platoon: the fight ends | 676 of 704 |
| Platoon: loses men | Platoon: men run | 4929 of 13692 |
| Platoon: loses Morale | Platoon: men run | 9366 of 35267 |
| Platoon: loses Morale | Platoon: surrenders when it is surrounded | 336 of 35267 |
| Platoon: loses men | Company: goes back without an Order | 2372 of 13692 |
| Platoon: loses men | Company: its commander's Trust changes | 2106 of 13692 |
| Platoon: loses men | Company: writes how many | 7776 of 13692 |
| Platoon: loses men | Company: the radio or its man is lost | 2878 of 13692 |
| Platoon: loses men | Branch General: the day ends worse | 3799 of 13692 |
| Platoon: men run | Platoon: fewer are left to fight | 1942 of 2590 |
| Platoon: runs | Platoon: others in the company lose Morale | 473 of 575 |
| Platoon: runs | Platoon: the rest of the company runs | 55 of 575 |
| Platoon: runs | Company: writes about it | 572 of 575 |
| Platoon: runs | Platoon: goes back to its post when it is calm | 503 of 575 |
| Platoon: surrenders | Company: writes about it | 131 of 132 |
| Platoon: surrenders | Platoon: loses its men | 78 of 132 |
| Platoon: beats off an attack | Platoon: gains Morale | 3948 of 3959 |
| Platoon: beats off an attack | Soviet group: retreat | 3827 of 3959 |
| Platoon: beats off an attack | Soviet group: surrender when they are surrounded | 78 of 3959 |
| Platoon: beats off an attack | Soviet group: their tanks go on alone | 28 of 3959 |
| Platoon: beats off an attack | Soviet commander: plans something else | 1073 of 3959 |
| Platoon: a fight ends | Company: writes about it | 4789 of 10613 |
| Platoon: loses its position | Platoon: loses Morale | 376 of 1463 |
| Platoon: loses its position | Soviet group: gain Morale | 1432 of 1463 |
| Platoon: loses its position | Platoon: surrenders when it is surrounded | 72 of 1463 |
| Platoon: loses its position | Platoon: goes back to its post later | 555 of 1463 |
| Platoon: strikes back at once | Platoon: the second fight ends | 226 of 242 |
| Platoon: goes back to its post | Platoon: is attacked there | 148 of 1432 |
| Platoon: loses a bunker | Platoon: the fight ends | 794 of 875 |
| Platoon: its anti-tank gun fires | Soviet group: lose tanks | 119 of 278 |
| Platoon: its anti-tank gun fires | Soviet group: lose men or Morale | 188 of 278 |
| Platoon: its anti-tank gun fires | Platoon: tanks destroy the gun | 23 of 278 |
| Platoon: takes a Strategic Point | Platoon: gains Morale | 67 of 69 |
| Platoon: takes a Strategic Point | Branch General: the depots get a different share | 37 of 69 |
| Platoon: takes a Strategic Point | Soviet commander: loses a depot | 3 of 69 |
| Platoon: takes a Strategic Point | Branch General: the day ends another way | 47 of 69 |
| Platoon: an Order arrives | Platoon: its leader tells the squads | 15 of 116 |
| Platoon: an Order arrives | Platoon: writes back | 101 of 116 |
| Platoon: an Order arrives | Platoon: goes back | 6 of 116 |
| Platoon: a Runner takes an Order | Platoon: the Order arrives | 2 of 5 |
| Platoon: writes a Report | Branch General: reads it | 965 of 1046 |
| Platoon: writes a Report | Platoon: the Report is lost | 20 of 1046 |
| Platoon: its leader commands a squad | Squad: does it | 995 of 1545 |
| Platoon: its leader commands a squad | Squad: refuses | 12 of 1545 |
| Platoon: its leader praises or blames a squad | Platoon: the squads trust them differently | 105 of 336 |
| Platoon: the squads trust their leader less | Squad: refuses | 16 of 90 |
| Platoon: the squads trust their leader differently | Squad: its Morale changes | 100 of 116 |
| Platoon: its leader tells a squad something | Squad: the Order arrives | 47 of 103 |
| Platoon: its leader tells a squad something | Platoon: the Runner falls and the Order is lost | 2 of 103 |
| Platoon: its wire is cut | Platoon: its messages go by Runner | 41 of 64 |
| Platoon: its wire is cut | Platoon: it is mended | 52 of 64 |
| Platoon: its radio is lost | Platoon: its messages go by Runner | 40 of 50 |
| Platoon: its radio is lost | Platoon: it works again | 9 of 50 |
| Platoon: engineers arrive | Platoon: the wire is mended | 52 of 52 |
| Platoon: engineers arrive | Platoon: they go back once it is mended | 52 of 52 |
| Platoon: its leader falls | Platoon: a sergeant takes over | 40 of 64 |
| Platoon: its leader falls | Platoon: the player becomes another leader | 24 of 64 |
| Platoon: new men arrive | Platoon: there are more of them | 21 of 21 |
| Platoon: new men arrive | Squad: gets some of them | 20 of 21 |
| Platoon: goes back | Platoon: writes about it | 29 of 34 |
| Squad: loses men | Platoon: loses them too | 664 of 664 |
| Squad: loses Morale | Platoon: loses Morale too | 1405 of 3377 |
| Squad: loses men or Morale | Squad: runs | 316 of 6920 |
| Squad: loses men or Morale | Platoon: goes back | 29 of 6920 |
| Squad: loses men or Morale | Platoon: writes about it | 145 of 6920 |
| Squad: runs | Platoon: fewer are left to fight | 46 of 50 |
| Squad: an Order arrives | Squad: its leader answers | 15 of 47 |
| Squad: its leader answers | Squad: their Standing changes | 45 of 132 |
| Squad: its leader writes a Report | Platoon: its leader reads it | 568 of 573 |
| Squad: its leader writes a Report | Squad: the Report is lost | 5 of 573 |
| Squad: its leader lies | Squad: their Standing falls | 8 of 76 |
| Squad: its leader's Standing falls | Platoon: punishes them | 1 of 1 |
| Squad: its leader falls | Squad: the player becomes another leader | 80 of 112 |
| Squad: its leader falls | Platoon: the player becomes the leader of a squad elsewhere | 32 of 112 |
| Squad: the player takes over there | Platoon: the player goes on in another platoon | 1 of 121 |
| Branch General: the War begins | Squad: its leader sends the player on a job | 3 of 43 |
| Branch General: a day begins | Squad: its leader sends the player on a job | 3 of 101 |
| Branch General: a day begins | Squad: their Standing rises | 1 of 101 |
| Squad: the player lets a job be | Platoon: punishes them | 29 of 72 |
| Squad: the player leaves the squad | Platoon: punishes them | 30 of 179 |
| Soviet commander: makes a plan | Soviet group: new ones arrive | 133 of 144 |
| Soviet commander: makes a plan | Soviet group: move | 99 of 144 |
| Soviet commander: makes a plan | Soviet commander: their guns fire | 28 of 144 |
| Soviet commander: makes a plan | Soviet commander: a truck with shells is loaded | 83 of 144 |
| Soviet commander: sends a group to defend a place | Soviet group: go there | 169 of 170 |
| Soviet commander: the guns get shells | Soviet commander: the guns fire | 23 of 586 |
| Soviet commander: the guns fire | Platoon: a wire is cut | 64 of 209 |
| Soviet commander: the guns fire | Squad: loses men or Morale | 74 of 209 |
| Soviet commander: the guns fire | Squad: its leader falls | 2 of 209 |
| Soviet commander: a truck is loaded | Soviet group: get supplies | 1722 of 3365 |
| Soviet commander: a truck is loaded | Soviet commander: the guns get shells | 586 of 3365 |
| Soviet commander: a truck is loaded | Soviet commander: the truck is lost | 146 of 3365 |
| Soviet commander: loses a depot | Soviet commander: the trucks there are lost | 2 of 3 |
| Soviet commander: a truck is lost | Soviet group: run short | 9 of 158 |
| Soviet group: new ones arrive | Soviet group: there are more men | 7474 of 7474 |
| Soviet group: new ones arrive | Soviet group: there are more tanks | 2032 of 7474 |
| Soviet group: new ones arrive | Soviet group: gather for an attack | 2588 of 7474 |
| Soviet group: gather | Soviet group: set out to attack | 6308 of 6899 |
| Soviet group: move | Company: writes that it sees them | 3992 of 31125 |
| Soviet group: attack | Platoon: is attacked | 4120 of 6896 |
| Soviet group: attack | Soviet group: take a Strategic Point | 99 of 6896 |
| Soviet group: move | Branch General: a truck is lost | 71 of 31125 |
| Soviet group: attack | Soviet group: hold what they took | 1508 of 6896 |
| Soviet group: move | Platoon: its anti-tank gun fires | 264 of 31125 |
| Soviet group: move | Soviet group: their tanks shell someone | 2365 of 31125 |
| Soviet group: move | Soviet commander: a truck for them is loaded | 1305 of 31125 |
| Soviet group: move | Soviet group: a group joins another | 1480 of 31125 |
| Soviet group: move | Company: meets them on a Patrol | 4 of 31125 |
| Soviet group: move | Squad: loses men or Morale to them | 1576 of 31125 |
| Soviet group: move | Squad: runs | 293 of 31125 |
| Soviet group: hold a place | Platoon: attacks them | 58 of 1584 |
| Soviet group: lose men or Morale | Platoon: the fight ends | 15253 of 37635 |
| Soviet group: lose men or Morale | Soviet group: retreat | 4344 of 37635 |
| Soviet group: retreat | Soviet group: wait until they are calm | 1551 of 5438 |
| Soviet group: retreat | Soviet group: leave | 3521 of 5438 |
| Soviet group: wait | Soviet group: gather again | 4311 of 6776 |
| Soviet group: move | Soviet group: those who are left wait behind the front | 3241 of 31125 |
| Soviet commander: makes a plan | Soviet group: those who went back wait behind the front | 88 of 144 |
| Platoon: is attacked | Squad: someone hits a man of his own side | 11 of 10454 |
| Branch General: a day begins | Squad: someone hits a man of his own side | 4 of 101 |
| Branch General: the War begins | Squad: someone hits a man of his own side | 5 of 43 |
| Squad: someone hits a man of his own side | Platoon: loses men or Morale | 13 of 21 |
| Platoon: is attacked | Platoon: someone hits a man of his own side | 2 of 10454 |
| Branch General: a day begins | Platoon: someone hits a man of his own side | 2 of 101 |
| Platoon: someone hits a man of his own side | Platoon: loses men or Morale | 2 of 2 |
| Platoon: is attacked | Squad: its leader tells them to fire | 21 of 10454 |
| Soviet group: move | Squad: its leader tells them to fire | 205 of 31125 |
| Soviet group: one group joins another | Soviet group: their men and tanks change groups | 854 of 857 |
| Soviet group: one group joins another | Soviet group: the group with nobody left leaves | 11 of 857 |
| Soviet group: tanks go on alone | Soviet group: they change groups | 99 of 99 |
| Soviet group: surrender | Soviet group: lose their men | 81 of 81 |
| Soviet group: their tanks shell a platoon | Platoon: loses men | 921 of 17296 |
| Soviet group: their tanks shell a platoon | Platoon: a leader falls | 3 of 17296 |
| Soviet group: their tanks shell a platoon | Squad: its leader falls | 5 of 17296 |
| Soviet group: their tanks shell a platoon | Platoon: loses Morale | 10161 of 17296 |
| Soviet group: their tanks shell a platoon | Squad: loses men or Morale | 112 of 17296 |
| Soviet group: take a Strategic Point | Soviet group: gain Morale | 137 of 144 |
| Soviet group: take a Strategic Point | Branch General: the depots get a different share | 62 of 144 |
| Soviet group: take a Strategic Point | Branch General: loses a depot | 2 of 144 |
| Soviet group: take a Strategic Point | Branch General: the day ends another way | 106 of 144 |
| Soviet group: take a Strategic Point | Platoon: takes it back | 59 of 144 |
| Platoon: takes a Strategic Point | Soviet group: take it back | 39 of 69 |
| Soviet group: get supplies | Soviet group: run short later | 24 of 35871 |
| Soviet group: run short | Soviet commander: a truck for them is loaded | 10 of 202 |
| Soviet group: attack | Soviet group: go over into the next Sector | 445 of 31125 |
| Soviet group: come from the next Sector | Soviet group: there are more men here | 445 of 445 |
| Soviet commander: makes a plan | Soviet group: a group from the next Sector joins in | 10 of 144 |
| Soviet group: come from the next Sector | Soviet group: go for what their new commander wants | 445 of 445 |
| Soviet group: come from the next Sector | Soviet group: use up the food and winter equipment they came with | 67 of 445 |
| Platoon: a fight ends | Soviet group: a group from the next Sector joins in | 35 of 10613 |
| Soviet group: go over into the next Sector | Soviet group: are gone from here | 445 of 445 |
| Platoon: runs or surrenders | Company: goes no further, because it is thrown back | 210 of 707 |
| Branch General: the War begins | Company: those who cover the border go back when it is time to | 18 of 43 |
| Branch General: the War begins | Branch General: its first day ends | 43 of 43 |
| Branch General: the War begins | Platoon: its Morale settles | 43 of 43 |
| Branch General: the War begins | Squad: its Morale settles | 16 of 43 |
| Branch General: the War begins | Company: writes for the first time | 43 of 43 |
| Branch General: the War begins | Platoon: its leader tells the squads | 9 of 43 |
| Branch General: the day ends | Branch General: punishes a Platoon Leader | 7 of 129 |
| Branch General: the day ends | Platoon: its leader punishes a Squad Leader | 6 of 129 |
| Company: writes a Report | Company: writes again when nothing new has happened | 35938 of 56827 |
| Company: goes back | Platoon: those who ran come back to it | 100 of 327 |
| Company: goes back | Platoon: its leader tells the squads | 2 of 327 |
| Platoon: gains Morale | Platoon: goes back to its post | 1439 of 24998 |
| Platoon: loses men | Platoon: the radio or its man is lost | 547 of 13692 |
| Platoon: is attacked | Platoon: gains Morale while it holds | 671 of 10454 |
| Platoon: is attacked | Platoon: men run | 1452 of 10454 |
| Platoon: is attacked | Squad: its leader falls | 29 of 10454 |
| Platoon: is attacked | Platoon: its leader tells the squads | 10 of 10454 |
| Platoon: attacks | Soviet group: their tanks shell it | 288 of 704 |
| Platoon: a fight ends | Platoon: its Morale settles | 4516 of 10613 |
| Platoon: a fight ends | Soviet group: their Morale settles, and some are left behind | 3167 of 10613 |
| Platoon: a fight ends | Platoon: is attacked again | 427 of 10613 |
| Platoon: a fight ends | Platoon: takes a Strategic Point | 12 of 10613 |
| Platoon: a fight ends | Platoon: goes back to its post | 825 of 10613 |
| Platoon: a fight ends | Soviet commander: sends a group against it | 182 of 10613 |
| Platoon: a fight ends | Soviet commander: calls for shells | 669 of 10613 |
| Platoon: a fight ends | Soviet commander: a truck for that group is loaded | 486 of 10613 |
| Platoon: a fight ends | Soviet group: their tanks shell someone else | 109 of 10613 |
| Platoon: surrenders | Platoon: others in the company lose Morale | 66 of 132 |
| Platoon: another leader takes over | Squad: gets another leader too | 32 of 73 |
| Squad: loses men or Morale, or recovers | Platoon: so does the platoon | 3572 of 6920 |
| Platoon: its leader lies | Branch General: punishes them | 36 of 195 |
| Squad: its leader lies | Platoon: punishes them | 12 of 76 |
| Squad: its leader answers an Order | Platoon: punishes them | 9 of 132 |
| Company: an Order has brought it here | Soviet commander: sends a group against it | 41 of 1058 |
| Soviet commander: makes a plan | Soviet commander: sends a group to defend a place | 6 of 144 |
| Soviet group: new ones arrive | Soviet group: their Morale settles | 7474 of 7474 |
| Soviet group: new ones arrive | Company: writes that it sees them | 76 of 7474 |
| Soviet group: new ones arrive | Platoon: loses men or Morale to them | 32 of 7474 |
| Soviet group: new ones arrive | Platoon: is attacked | 16 of 7474 |
| Soviet group: new ones arrive | Soviet group: their tanks shell someone | 58 of 7474 |
| Soviet group: new ones arrive | Soviet commander: a truck for them is loaded | 200 of 7474 |
| Soviet group: move | Soviet group: move on | 23501 of 31125 |
| Soviet group: move | Soviet group: lose men, tanks or Morale to Finns near them | 291 of 31125 |
| Soviet group: move | Soviet group: their tanks go on alone | 99 of 31125 |
| Soviet group: move | Soviet group: take a Strategic Point | 129 of 31125 |
| Soviet group: move | Soviet group: their anti-tank gun is lost | 16 of 31125 |
| Soviet group: move | Platoon: loses men or Morale when they come close | 1166 of 31125 |
| Soviet group: move | Platoon: is attacked where they are | 4238 of 31125 |
| Soviet group: move | Platoon: its leader falls | 429 of 31125 |
| Soviet group: move | Squad: its leader falls | 623 of 31125 |
| Branch General: the guns fire | Soviet commander: a truck is lost | 5 of 2116 |
| Company: an Order has brought it here | Soviet commander: a truck is lost | 16 of 1058 |
| Company: an Order has brought it here | Company: writes what it sees from there | 1046 of 1058 |
| Company: an Order has brought it here | Platoon: its leader tells the squads | 13 of 1058 |
| Company: an Order arrives | Company: goes no further, because it is thrown back | 204 of 1058 |
| Company: goes back | Company: goes no further, because it is thrown back | 120 of 327 |
| Platoon: a fight ends | Company: goes no further, because it is thrown back | 637 of 10613 |
| Company: goes back | Platoon: takes a Strategic Point there | 9 of 327 |
| Platoon: goes back to its post | Platoon: takes a Strategic Point there | 6 of 1432 |
| Platoon: goes back to its post | Platoon: attacks | 1 of 1432 |
| Platoon: goes back to its post | Soviet commander: a truck is lost | 7 of 1432 |
| Company: goes back | Soviet commander: a truck is lost | 4 of 327 |
| Platoon: runs | Platoon: takes a Strategic Point that is empty | 7 of 575 |
| Platoon: gets supplies | Platoon: its leader asks for more | 8 of 21 |
| Platoon: attacks | Platoon: men run | 142 of 704 |
| Platoon: is attacked | Platoon: surrenders when it is surrounded | 57 of 10454 |
| Platoon: loses men | Platoon: surrenders when it is surrounded | 271 of 13692 |
| Platoon: loses men | Platoon: goes back | 138 of 13692 |
| Platoon: loses Morale | Platoon: goes back | 130 of 35267 |
| Platoon: is attacked | Platoon: goes back | 25 of 10454 |
| Platoon: attacks | Platoon: goes back | 7 of 704 |
| Soviet group: lose men or Morale | Soviet group: surrender when they are surrounded | 15 of 37635 |
| Soviet group: move | Platoon: attacks them where they are | 157 of 31125 |
| Soviet group: get supplies | Soviet group: have enough again | 6 of 35871 |
| Soviet group: tanks go on alone | Soviet group: they take a Strategic Point | 4 of 99 |
| Soviet group: tanks go on alone | Soviet group: their anti-tank gun is lost | 2 of 99 |
| Soviet group: move | Platoon: men leave their line when they are too close | 572 of 31125 |
| Platoon: a fight ends | Platoon: its leader tells the squads | 12 of 10613 |
| Platoon: a fight ends | Soviet commander: a truck is lost to those who fought | 10 of 10613 |
| Branch General: the War begins | Company: reaches its first place | 8 of 43 |
| Soviet group: new ones arrive | Soviet group: a group joins another | 2 of 7474 |
| Branch General: the War begins | Company: uses up the food and winter equipment it began with | 6 of 43 |
| Soviet group: new ones arrive | Soviet group: use up the food and winter equipment they came with | 9 of 7474 |
| Platoon: new men fill it again | Platoon: takes a Strategic Point that is empty | 3 of 4824 |
| Soviet group: run short | Soviet group: have enough again | 14 of 202 |
| Soviet group: tanks go on alone | Soviet group: they move | 78 of 99 |
| Soviet group: move | Soviet group: their tanks break down | 70 of 31125 |
| Soviet group: their tanks break down | Soviet group: lose tanks | 72 of 72 |
| Soviet group: tanks go on alone | Soviet group: they shell someone | 89 of 99 |
| Soviet group: tanks go on alone | Platoon: loses men or Morale to them | 7 of 99 |
| Soviet group: tanks go on alone | Squad: its men or Morale change | 22 of 99 |
| Soviet group: tanks go on alone | Squad: its leader falls | 7 of 99 |
| Soviet group: tanks go on alone | Company: writes that it sees them | 53 of 99 |
| Branch General: a day begins | General above the division: orders the division to do something | 24 of 144 |
| Branch General: an Order from above arrives | General above the division: orders the division to do something | 12 of 24 |
| General above the division: orders the division to do something | Branch General: the Order from above arrives | 24 of 24 |
| Branch General: an Order from above arrives | Branch General: sends Orders for it | 4 of 24 |
| Soviet commander: makes a plan | Soviet commander: is told what to do | 7 of 144 |
| Soviet commander: makes a plan | Soviet commander: sends men to another division | 15 of 144 |
| Soviet commander: makes a plan | Soviet commander: gets men from another division | 2 of 144 |
| Platoon: beats off an attack | Soviet commander: is told what to do | 24 of 3959 |
| Platoon: beats off an attack | Soviet commander: sends men to another division | 27 of 3959 |
| Platoon: beats off an attack | Soviet commander: gets men from another division | 5 of 3959 |
| Soviet commander: is told what to do | Soviet commander: makes a plan | 5 of 9 |
