# Every link between the levels

What should lead to what, and whether it has in 33 battles. The "times" say how often something came of the cause, out of how often it happened. The rules are in [causes and effects](causes.md#every-expected-link).

This file is written by `cargo test --release -p simulation --test expected -- --ignored`.

## Without effect: 51

The cause happened, but nothing came of it.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: the guns fire | Soviet group: tanks that are cut off are given up | 0 of 2190 |
| Branch General: the guns fire | Platoon: a wire is cut by its own guns | 0 of 2190 |
| Branch General: removes or executes a commander | Company: the company obeys what its commander refused | 0 of 43 |
| Branch General: reads a Report | Company: no truck gets through | 0 of 40292 |
| Branch General: finds out about a lie | Platoon: its leader's Standing falls | 0 of 7 |
| Company: passes on an Order | Platoon: a Runner takes it, because nothing else gets there | 0 of 13 |
| Company: its commander refuses | Company: the company obeys once they are punished | 0 of 28 |
| Platoon: attacks | Company: runs short of rounds | 0 of 508 |
| Platoon: attacks | Soviet group: run short of rounds | 0 of 508 |
| Platoon: is attacked | Soviet group: run short of rounds | 0 of 7968 |
| Platoon: takes a Strategic Point | Soviet commander: loses a depot | 0 of 76 |
| Platoon: its leader lies | Platoon: the leader's Standing falls | 0 of 163 |
| Platoon: its leader tells a squad something | Platoon: the Runner falls and the Order is lost | 0 of 92 |
| Squad: runs | Squad: its leader's Standing falls | 0 of 40 |
| Squad: its leader writes a Report | Squad: the Report is lost | 0 of 653 |
| Branch General: a day begins | Squad: their Standing rises | 0 of 96 |
| Squad: the player runs from the enemy | Squad: their Standing falls | 0 of 1 |
| Squad: the player runs from the enemy | Platoon: punishes them | 0 of 1 |
| Soviet commander: a truck is lost | Soviet group: run short | 0 of 55 |
| Squad: someone hits a man of his own side | Squad: loses men or Morale | 0 of 24 |
| Branch General: the War begins | Platoon: someone hits a man of his own side | 0 of 31 |
| Platoon: someone hits a man of his own side | Squad: loses men or Morale | 0 of 1 |
| Platoon: someone hits a man of his own side | Platoon: loses men or Morale | 0 of 1 |
| Squad: someone hits a man of his own side | Squad: their Standing falls | 0 of 24 |
| Squad: someone hits a man of his own side | Platoon: punishes them | 0 of 24 |
| Platoon: its leader hits a man of his own side | Platoon: the squads trust them less | 0 of 1 |
| Platoon: its leader hits a man of his own side | Branch General: punishes them | 0 of 1 |
| Soviet group: take a Strategic Point | Branch General: loses a depot | 0 of 128 |
| Soviet group: take a Strategic Point | Company: no truck gets through | 0 of 128 |
| Soviet group: run short of food or winter equipment | Soviet group: are hungry or cold | 0 of 2 |
| Soviet group: run short | Soviet commander: a truck for them is loaded | 0 of 2 |
| Soviet group: get supplies | Soviet group: are less hungry or cold | 0 of 12155 |
| Soviet group: attack | Soviet group: go over into the next Sector | 0 of 27518 |
| Branch General: sends an Order to a company | Company: the Order is lost | 0 of 1109 |
| Platoon: goes back to its post | Platoon: attacks | 0 of 1868 |
| Platoon: goes back to its post | Soviet commander: a truck is lost | 0 of 1868 |
| Soviet group: lose men or Morale | Soviet group: surrender when they are surrounded | 0 of 36758 |
| Platoon: another leader takes over | Platoon: the next one takes over from them | 0 of 57 |
| Platoon: another leader takes over | Platoon: men who were away are back | 0 of 57 |
| Platoon: a fight ends | Platoon: its leader's Standing changes | 0 of 8100 |
| Platoon: a fight ends | Squad: its leader's Standing changes | 0 of 8100 |
| Branch General: the War begins | Company: reaches its first place | 0 of 31 |
| Soviet group: new ones arrive | Soviet group: a group joins another | 0 of 6408 |
| Soviet group: new ones arrive | Soviet group: take a Strategic Point | 0 of 6408 |
| Platoon: runs | Platoon: its leader tells the squads | 0 of 737 |
| Branch General: the War begins | Company: uses up the food and winter equipment it began with | 0 of 31 |
| Soviet group: new ones arrive | Soviet group: use up the food and winter equipment they came with | 0 of 6408 |
| Soviet group: tanks go on alone | Soviet commander: a truck for them is loaded | 0 of 172 |
| Soviet group: tanks go on alone | Squad: its leader falls | 0 of 172 |
| Branch General: a day begins | Tank company: a higher Post lends them | 0 of 127 |
| Branch General: a day begins | Tank company: a higher Post wants them back | 0 of 127 |

## Never happened: 36

The cause didn't happen in any of these battles.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: loses a depot | Branch General: the trucks there are lost | 0 of 0 |
| Company: no truck gets through | Company: runs short | 0 of 0 |
| Platoon: its leader's Standing falls | Branch General: punishes them | 0 of 0 |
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

## Working: 356

Something came of it at least once.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: sends an Order to a company | Company: the Order arrives | 977 of 1109 |
| Branch General: sends an Order to a company | Company: a Runner takes it, because nothing else gets there | 80 of 1109 |
| Branch General: sends an Order to a platoon | Platoon: the Order arrives | 98 of 104 |
| Branch General: sends an Order to a platoon | Platoon: a Runner takes it, because nothing else gets there | 5 of 104 |
| Branch General: calls for shells | Branch General: the guns fire | 779 of 779 |
| Branch General: the guns fire | Soviet group: lose men | 1526 of 2190 |
| Branch General: the guns fire | Soviet group: lose Morale | 1946 of 2190 |
| Branch General: the guns fire | Platoon: loses men or Morale to its own guns | 1 of 2190 |
| Branch General: the guns fire | Squad: loses men or Morale to its own guns | 1 of 2190 |
| Branch General: the guns fire | Branch General: a truck with new shells is loaded | 137 of 2190 |
| Branch General: the guns get shells | Branch General: the guns fire | 137 of 628 |
| Branch General: sends engineers | Company: the engineers arrive | 256 of 318 |
| Branch General: sends engineers | Platoon: the engineers arrive | 62 of 318 |
| Branch General: sends a radio or its man | Company: the radio works again | 548 of 576 |
| Branch General: sends a radio or its man | Platoon: the radio works again | 16 of 576 |
| Branch General: sends the reserve | Platoon: new men arrive | 17 of 18 |
| Branch General: gives a company priority | Branch General: a truck for it is loaded | 51 of 60 |
| Branch General: removes or executes a commander | Company: every commander is more afraid | 29 of 43 |
| Branch General: removes or executes a commander | Company: commanders trust the Branch General less | 12 of 43 |
| Branch General: removes or executes a commander | Company: a Replacement takes over | 36 of 43 |
| Branch General: executes a commander who did nothing wrong | Branch General: their own Standing falls | 4 of 6 |
| Branch General: reads a Report | Branch General: sends an Order | 641 of 40292 |
| Branch General: reads of enemies | Branch General: calls for shells | 770 of 12961 |
| Branch General: reads that a wire is cut | Branch General: sends engineers | 310 of 346 |
| Branch General: reads that a radio is lost | Branch General: sends a radio or its man | 568 of 680 |
| Branch General: reads that a company runs short | Branch General: gives it priority | 30 of 68 |
| Branch General: reads that a platoon needs help | Branch General: sends the reserve | 18 of 566 |
| Branch General: reads a Report | Branch General: a truck for that company is loaded | 1705 of 40292 |
| Branch General: reads a Report | Branch General: finds out that it was a lie | 7 of 40292 |
| Branch General: the day ends | Branch General: their Standing changes | 99 of 116 |
| Branch General: the day ends | Company: its commander's Trust changes | 96 of 116 |
| Branch General: the day ends | Company: its commander's Standing changes | 96 of 116 |
| Branch General: the day ends | Platoon: its leader's Standing changes | 8 of 116 |
| Branch General: the day ends | Squad: its leader's Standing changes | 10 of 116 |
| Branch General: the day ends | Branch General: a side wins | 17 of 116 |
| Branch General: the day ends | Branch General: the next day begins | 96 of 116 |
| Branch General: a side wins | Branch General: their Standing changes | 17 of 17 |
| Branch General: a day begins | Branch General: the depots are filled | 96 of 96 |
| Branch General: a day begins | Branch General: sends the day's Orders | 93 of 96 |
| Branch General: a day begins | Branch General: resets who has priority | 17 of 96 |
| Branch General: a day begins | Branch General: the day ends | 79 of 96 |
| Branch General: a day begins | Soviet commander: makes a plan | 96 of 96 |
| Branch General: a day begins | Platoon: its men trust their leader differently | 11 of 96 |
| Branch General: a day begins | Company: a radio breaks by itself | 78 of 96 |
| Branch General: a day begins | Platoon: a radio breaks by itself | 11 of 96 |
| Branch General: the depots are filled | Branch General: a truck is loaded | 79 of 96 |
| Branch General: a truck is loaded | Company: gets supplies | 1924 of 2634 |
| Branch General: a truck is loaded | Branch General: the guns get shells | 628 of 2634 |
| Branch General: a truck is loaded | Branch General: the truck is lost | 47 of 2634 |
| Branch General: a truck is lost | Company: runs short | 3 of 56 |
| Branch General: the War begins | Soviet commander: makes a plan | 31 of 31 |
| Branch General: the War begins | Branch General: sends the first Orders | 20 of 31 |
| Company: an Order arrives | Company: reaches the place | 637 of 1040 |
| Company: an Order arrives | Company: its commander refuses | 28 of 1040 |
| Company: an Order arrives | Company: goes back | 231 of 1040 |
| Company: an Order arrives | Company: confirms it | 1017 of 1040 |
| Company: an Order for a Patrol arrives | Company: sends a Patrol | 81 of 86 |
| Company: an Order arrives | Platoon: attacks | 98 of 1040 |
| Company: an Order arrives | Platoon: is attacked where it was sent | 396 of 1040 |
| Company: an Order arrives | Platoon: takes a Strategic Point | 40 of 1040 |
| Company: an Order arrives | Company: passes it on to the player's platoon | 6 of 1040 |
| Company: passes on an Order | Platoon: the Order arrives | 11 of 13 |
| Company: a Runner takes an Order | Company: the Order arrives | 63 of 80 |
| Company: a Runner takes an Order | Company: the Order is lost | 15 of 80 |
| Company: its commander refuses | Company: the commander's Standing falls | 16 of 28 |
| Company: its commander lies | Company: the commander's Standing falls | 374 of 1309 |
| Company: goes back without an Order | Company: the commander's Standing falls | 181 of 279 |
| Company: its commander's Standing falls | Branch General: removes them | 29 of 198 |
| Company: goes back | Company: writes about it | 279 of 319 |
| Company: goes back | Company: reaches the place | 156 of 319 |
| Company: goes back | Platoon: is attacked where it went | 159 of 319 |
| Company: goes back | Company: tells the player's platoon to go back | 7 of 319 |
| Company: reaches a place | Company: writes about it | 796 of 796 |
| Company: writes a Report | Branch General: reads it | 39326 of 40231 |
| Company: writes a Report | Company: the Report is lost | 707 of 40231 |
| Company: sends a Runner with a Report | Platoon: loses a man for it | 378 of 40231 |
| Company: its commander trusts the Branch General less | Company: refuses an Order | 36 of 308 |
| Company: its commander's Trust changes | Platoon: its Morale at rest changes | 693 of 831 |
| Company: its commander is more afraid | Company: lies in a Report | 78 of 261 |
| Company: its commander is more afraid | Platoon: men run later, but more at once | 161 of 261 |
| Company: a wire is cut | Company: its Reports go by Runner | 263 of 301 |
| Company: a wire is cut | Company: its Orders come by Runner | 7 of 301 |
| Company: a wire is cut | Company: it is mended | 210 of 301 |
| Company: its radio is lost | Company: its Reports go by Runner | 612 of 703 |
| Company: its radio is lost | Company: its Orders come by Runner | 49 of 703 |
| Company: its radio is lost | Company: it works again | 123 of 703 |
| Company: engineers arrive | Company: the wire is mended | 167 of 256 |
| Company: engineers arrive | Company: a bunker is rebuilt | 72 of 256 |
| Company: engineers arrive | Company: they go back once nothing is left to repair | 242 of 256 |
| Company: a bunker is rebuilt | Company: the engineers go back | 58 of 211 |
| Company: the wire is mended | Company: the engineers go back | 101 of 210 |
| Company: sends a Patrol | Company: writes what it saw | 81 of 81 |
| Company: sends a Patrol | Company: raids Soviets who rest | 8 of 81 |
| Company: sends a Patrol | Company: the Patrol is caught | 8 of 81 |
| Company: sends a Patrol | Platoon: gives men for it, and gets them back | 81 of 81 |
| Company: its Patrol raids Soviets | Soviet group: lose men | 8 of 8 |
| Company: its Patrol raids Soviets | Soviet group: lose Morale | 8 of 8 |
| Company: its Patrol raids Soviets | Company: the Patrol is caught | 5 of 8 |
| Company: its Patrol raids Soviets or is caught | Company: writes about it | 18 of 18 |
| Company: its Patrol raids Soviets or is caught | Platoon: gets back those who are left | 16 of 18 |
| Company: gets supplies | Platoon: gets new men | 986 of 1929 |
| Company: gets supplies | Platoon: the player's platoon gets new men | 14 of 1929 |
| Company: gets supplies | Company: has enough again | 40 of 1929 |
| Company: gets supplies | Company: runs short later | 40 of 1929 |
| Company: gets supplies | Company: is less hungry or cold | 6 of 1929 |
| Company: runs short | Company: asks for supplies | 50 of 84 |
| Company: runs short of food or winter equipment | Company: is hungry or cold | 10 of 80 |
| Company: runs short of rounds | Platoon: its fight ends another way | 3 of 4 |
| Company: runs short | Company: has enough again | 72 of 84 |
| Company: is hungry or cold | Platoon: loses Morale | 31 of 35 |
| Company: is still hungry or cold | Platoon: men fall sick | 14 of 62 |
| Company: is fed and warm again | Platoon: gains Morale | 29 of 30 |
| Platoon: is attacked | Platoon: loses men | 6436 of 7968 |
| Platoon: is attacked | Platoon: loses Morale | 6179 of 7968 |
| Platoon: is attacked | Soviet group: lose men | 6539 of 7968 |
| Platoon: is attacked | Soviet group: lose tanks | 1033 of 7968 |
| Platoon: is attacked | Soviet group: lose Morale | 6500 of 7968 |
| Platoon: is attacked | Squad: loses men or Morale | 102 of 7968 |
| Platoon: is attacked | Squad: runs | 22 of 7968 |
| Platoon: is attacked | Platoon: a bunker is lost | 784 of 7968 |
| Platoon: is attacked | Company: a wire is cut | 301 of 7968 |
| Platoon: is attacked | Platoon: its own wire is cut | 17 of 7968 |
| Platoon: is attacked | Platoon: its radio is lost | 18 of 7968 |
| Platoon: is attacked | Platoon: its leader falls | 26 of 7968 |
| Platoon: is attacked | Company: runs short of rounds | 36 of 7968 |
| Platoon: is attacked | Platoon: the fight ends | 7234 of 7968 |
| Platoon: is attacked | Soviet group: their tanks shell it | 4404 of 7968 |
| Platoon: attacks | Soviet group: lose men or Morale | 397 of 508 |
| Platoon: attacks | Platoon: loses men or Morale | 487 of 508 |
| Platoon: attacks | Platoon: the fight ends | 489 of 508 |
| Platoon: loses men | Platoon: men run | 5859 of 15649 |
| Platoon: loses Morale | Platoon: men run | 13549 of 50329 |
| Platoon: loses Morale | Platoon: surrenders when it is surrounded | 268 of 50329 |
| Platoon: loses men | Company: goes back without an Order | 2965 of 15649 |
| Platoon: loses men | Company: its commander's Trust changes | 2481 of 15649 |
| Platoon: loses men | Company: writes how many | 8714 of 15649 |
| Platoon: loses men | Company: the radio or its man is lost | 3622 of 15649 |
| Platoon: loses men | Branch General: the day ends worse | 4229 of 15649 |
| Platoon: men run | Platoon: fewer are left to fight | 2581 of 3379 |
| Platoon: runs | Platoon: others in the company lose Morale | 607 of 737 |
| Platoon: runs | Platoon: the rest of the company runs | 59 of 737 |
| Platoon: runs | Company: writes about it | 728 of 737 |
| Platoon: runs | Platoon: goes back to its post when it is calm | 624 of 737 |
| Platoon: surrenders | Company: writes about it | 101 of 108 |
| Platoon: surrenders | Platoon: loses its men | 64 of 108 |
| Platoon: beats off an attack | Platoon: gains Morale | 4078 of 4085 |
| Platoon: beats off an attack | Soviet group: retreat | 3961 of 4085 |
| Platoon: beats off an attack | Soviet group: surrender when they are surrounded | 78 of 4085 |
| Platoon: beats off an attack | Soviet group: their tanks go on alone | 32 of 4085 |
| Platoon: beats off an attack | Soviet commander: plans something else | 1081 of 4085 |
| Platoon: a fight ends | Company: writes about it | 5319 of 8100 |
| Platoon: loses its position | Platoon: loses Morale | 613 of 2079 |
| Platoon: loses its position | Soviet group: gain Morale | 2067 of 2079 |
| Platoon: loses its position | Platoon: surrenders when it is surrounded | 63 of 2079 |
| Platoon: loses its position | Platoon: goes back to its post later | 926 of 2079 |
| Platoon: strikes back at once | Platoon: the second fight ends | 376 of 403 |
| Platoon: goes back to its post | Platoon: is attacked there | 285 of 1868 |
| Platoon: loses a bunker | Platoon: the fight ends | 997 of 1087 |
| Platoon: its anti-tank gun fires | Soviet group: lose tanks | 170 of 317 |
| Platoon: its anti-tank gun fires | Soviet group: lose men or Morale | 225 of 317 |
| Platoon: its anti-tank gun fires | Platoon: tanks destroy the gun | 21 of 317 |
| Platoon: takes a Strategic Point | Platoon: gains Morale | 76 of 76 |
| Platoon: takes a Strategic Point | Branch General: the depots get a different share | 37 of 76 |
| Platoon: takes a Strategic Point | Branch General: the day ends another way | 47 of 76 |
| Platoon: an Order arrives | Platoon: its leader tells the squads | 12 of 111 |
| Platoon: an Order arrives | Platoon: writes back | 100 of 111 |
| Platoon: an Order arrives | Platoon: goes back | 9 of 111 |
| Platoon: a Runner takes an Order | Platoon: the Order arrives | 2 of 5 |
| Platoon: a Runner takes an Order | Platoon: the Order is lost | 3 of 5 |
| Platoon: writes a Report | Branch General: reads it | 961 of 1036 |
| Platoon: writes a Report | Platoon: the Report is lost | 24 of 1036 |
| Platoon: its leader commands a squad | Squad: does it | 641 of 1663 |
| Platoon: its leader commands a squad | Squad: refuses | 501 of 1663 |
| Platoon: its leader praises or blames a squad | Platoon: the squads trust them differently | 74 of 336 |
| Platoon: the squads trust their leader less | Squad: refuses | 24 of 60 |
| Platoon: the squads trust their leader differently | Squad: its Morale changes | 72 of 85 |
| Platoon: its leader tells a squad something | Squad: the Order arrives | 41 of 92 |
| Platoon: sends a squad more men | Squad: gets them | 1 of 1 |
| Platoon: reads a squad's Report | Platoon: sends it more men | 1 of 653 |
| Platoon: its wire is cut | Platoon: its messages go by Runner | 45 of 72 |
| Platoon: its wire is cut | Platoon: it is mended | 62 of 72 |
| Platoon: its radio is lost | Platoon: its messages go by Runner | 33 of 39 |
| Platoon: its radio is lost | Platoon: it works again | 18 of 39 |
| Platoon: engineers arrive | Platoon: the wire is mended | 62 of 62 |
| Platoon: engineers arrive | Platoon: they go back once it is mended | 62 of 62 |
| Platoon: its leader falls | Platoon: a sergeant takes over | 33 of 55 |
| Platoon: its leader falls | Platoon: the player becomes another leader | 22 of 55 |
| Platoon: new men arrive | Platoon: there are more of them | 22 of 22 |
| Platoon: new men arrive | Squad: gets some of them | 21 of 22 |
| Platoon: goes back | Platoon: writes about it | 25 of 28 |
| Squad: loses men | Platoon: loses them too | 515 of 516 |
| Squad: loses Morale | Platoon: loses Morale too | 1196 of 3168 |
| Squad: loses men or Morale | Squad: runs | 288 of 5763 |
| Squad: loses men or Morale | Platoon: goes back | 17 of 5763 |
| Squad: loses men or Morale | Platoon: writes about it | 126 of 5763 |
| Squad: runs | Platoon: fewer are left to fight | 37 of 40 |
| Squad: an Order arrives | Squad: its leader answers | 12 of 41 |
| Squad: its leader answers | Squad: their Standing changes | 38 of 132 |
| Squad: its leader writes a Report | Platoon: its leader reads it | 653 of 653 |
| Squad: its leader lies | Squad: their Standing falls | 17 of 82 |
| Squad: its leader's Standing falls | Platoon: punishes them | 5 of 5 |
| Squad: its leader falls | Squad: the player becomes another leader | 45 of 63 |
| Squad: its leader falls | Platoon: the player becomes the leader of a squad elsewhere | 18 of 63 |
| Squad: the player takes over there | Platoon: the player goes on in another platoon | 1 of 72 |
| Branch General: the War begins | Squad: its leader sends the player on a job | 3 of 31 |
| Branch General: a day begins | Squad: its leader sends the player on a job | 3 of 96 |
| Branch General: the War begins | Squad: their Standing rises | 1 of 31 |
| Squad: the player lets a job be | Squad: their Standing falls | 3 of 70 |
| Squad: the player lets a job be | Platoon: punishes them | 3 of 70 |
| Squad: the player leaves the squad | Squad: their Standing falls | 33 of 501 |
| Squad: the player leaves the squad | Platoon: punishes them | 21 of 501 |
| Soviet commander: makes a plan | Soviet group: new ones arrive | 127 of 127 |
| Soviet commander: makes a plan | Soviet group: move | 96 of 127 |
| Soviet commander: makes a plan | Soviet commander: their guns fire | 32 of 127 |
| Soviet commander: makes a plan | Soviet commander: a truck with shells is loaded | 79 of 127 |
| Soviet commander: sends a group to defend a place | Soviet group: go there | 99 of 101 |
| Soviet commander: the guns get shells | Soviet commander: the guns fire | 38 of 583 |
| Soviet commander: the guns fire | Platoon: a wire is cut | 72 of 249 |
| Soviet commander: the guns fire | Squad: loses men or Morale | 83 of 249 |
| Soviet commander: the guns fire | Squad: its leader falls | 3 of 249 |
| Soviet commander: the guns fire | Platoon: its leader falls | 1 of 249 |
| Soviet commander: a truck is loaded | Soviet group: get supplies | 905 of 1671 |
| Soviet commander: a truck is loaded | Soviet commander: the guns get shells | 582 of 1671 |
| Soviet commander: a truck is loaded | Soviet commander: the truck is lost | 47 of 1671 |
| Soviet group: new ones arrive | Soviet group: there are more men | 6408 of 6408 |
| Soviet group: new ones arrive | Soviet group: there are more tanks | 1899 of 6408 |
| Soviet group: new ones arrive | Soviet group: gather for an attack | 1426 of 6408 |
| Soviet group: gather | Soviet group: set out to attack | 5229 of 5749 |
| Soviet group: move | Company: writes that it sees them | 4345 of 27518 |
| Soviet group: attack | Platoon: is attacked | 4195 of 5317 |
| Soviet group: attack | Soviet group: take a Strategic Point | 79 of 5317 |
| Soviet group: move | Branch General: a truck is lost | 33 of 27518 |
| Soviet group: attack | Soviet group: hold what they took | 515 of 5317 |
| Soviet group: move | Platoon: its anti-tank gun fires | 307 of 27518 |
| Soviet group: move | Soviet group: their tanks shell someone | 2728 of 27518 |
| Soviet group: move | Soviet commander: a truck for them is loaded | 565 of 27518 |
| Soviet group: move | Soviet group: a group joins another | 1446 of 27518 |
| Soviet group: move | Company: meets them on a Patrol | 9 of 27518 |
| Soviet group: move | Squad: loses men or Morale to them | 1166 of 27518 |
| Soviet group: move | Squad: runs | 181 of 27518 |
| Soviet group: hold a place | Platoon: attacks them | 52 of 670 |
| Soviet group: lose men or Morale | Platoon: the fight ends | 17281 of 36758 |
| Soviet group: lose men or Morale | Soviet group: retreat | 4373 of 36758 |
| Soviet group: retreat | Soviet group: wait until they are calm | 1557 of 5658 |
| Soviet group: retreat | Soviet group: leave | 3826 of 5658 |
| Soviet group: wait | Soviet group: gather again | 4323 of 6277 |
| Soviet group: move | Soviet group: those who are left wait behind the front | 3279 of 27518 |
| Soviet commander: makes a plan | Soviet group: those who went back wait behind the front | 96 of 127 |
| Platoon: is attacked | Squad: someone hits a man of his own side | 14 of 7968 |
| Branch General: a day begins | Squad: someone hits a man of his own side | 6 of 96 |
| Branch General: the War begins | Squad: someone hits a man of his own side | 1 of 31 |
| Squad: someone hits a man of his own side | Platoon: loses men or Morale | 15 of 24 |
| Platoon: is attacked | Platoon: someone hits a man of his own side | 1 of 7968 |
| Branch General: a day begins | Platoon: someone hits a man of his own side | 1 of 96 |
| Platoon: is attacked | Squad: its leader tells them to fire | 13 of 7968 |
| Soviet group: move | Squad: its leader tells them to fire | 88 of 27518 |
| Soviet group: one group joins another | Soviet group: their men and tanks change groups | 815 of 818 |
| Soviet group: one group joins another | Soviet group: the group with nobody left leaves | 13 of 818 |
| Soviet group: tanks go on alone | Soviet group: they change groups | 172 of 172 |
| Soviet group: surrender | Soviet group: lose their men | 78 of 78 |
| Soviet group: their tanks shell a platoon | Platoon: loses men | 965 of 21526 |
| Soviet group: their tanks shell a platoon | Platoon: loses Morale | 15171 of 21526 |
| Soviet group: their tanks shell a platoon | Squad: loses men or Morale | 59 of 21526 |
| Soviet group: take a Strategic Point | Soviet group: gain Morale | 125 of 128 |
| Soviet group: take a Strategic Point | Branch General: the depots get a different share | 51 of 128 |
| Soviet group: take a Strategic Point | Branch General: the day ends another way | 88 of 128 |
| Soviet group: take a Strategic Point | Platoon: takes it back | 71 of 128 |
| Platoon: takes a Strategic Point | Soviet group: take it back | 51 of 76 |
| Soviet group: get supplies | Soviet group: run short later | 1 of 12155 |
| Branch General: the War begins | Platoon: its Morale settles | 31 of 31 |
| Branch General: the War begins | Squad: its Morale settles | 16 of 31 |
| Branch General: the War begins | Company: writes for the first time | 31 of 31 |
| Branch General: the War begins | Company: a radio breaks by itself | 28 of 31 |
| Branch General: the War begins | Platoon: its leader tells the squads | 9 of 31 |
| Branch General: the day ends | Branch General: punishes a Platoon Leader | 5 of 116 |
| Branch General: the day ends | Platoon: its leader punishes a Squad Leader | 3 of 116 |
| Company: writes a Report | Company: writes again when nothing new has happened | 17497 of 40231 |
| Company: goes back | Platoon: those who ran come back to it | 102 of 319 |
| Company: goes back | Platoon: its leader tells the squads | 3 of 319 |
| Platoon: gains Morale | Platoon: goes back to its post | 1865 of 20505 |
| Platoon: loses men | Platoon: the radio or its man is lost | 284 of 15649 |
| Platoon: is attacked | Platoon: gains Morale while it holds | 504 of 7968 |
| Platoon: is attacked | Platoon: men run | 1701 of 7968 |
| Platoon: is attacked | Squad: its leader falls | 21 of 7968 |
| Platoon: is attacked | Platoon: its leader tells the squads | 9 of 7968 |
| Platoon: attacks | Soviet group: their tanks shell it | 296 of 508 |
| Platoon: a fight ends | Platoon: its Morale settles | 5087 of 8100 |
| Platoon: a fight ends | Soviet group: their Morale settles, and some are left behind | 3401 of 8100 |
| Platoon: a fight ends | Platoon: is attacked again | 732 of 8100 |
| Platoon: a fight ends | Platoon: takes a Strategic Point | 15 of 8100 |
| Platoon: a fight ends | Platoon: goes back to its post | 1150 of 8100 |
| Platoon: a fight ends | Soviet commander: sends a group against it | 76 of 8100 |
| Platoon: a fight ends | Soviet commander: calls for shells | 808 of 8100 |
| Platoon: a fight ends | Soviet commander: a truck for that group is loaded | 605 of 8100 |
| Platoon: a fight ends | Soviet group: their tanks shell someone else | 214 of 8100 |
| Platoon: surrenders | Platoon: others in the company lose Morale | 50 of 108 |
| Platoon: another leader takes over | Squad: gets another leader too | 18 of 57 |
| Squad: loses men or Morale, or recovers | Platoon: so does the platoon | 2843 of 5763 |
| Platoon: its leader lies | Branch General: punishes them | 36 of 163 |
| Squad: its leader lies | Platoon: punishes them | 8 of 82 |
| Squad: its leader answers an Order | Platoon: punishes them | 4 of 132 |
| Company: an Order has brought it here | Soviet commander: sends a group against it | 23 of 1040 |
| Soviet commander: makes a plan | Soviet commander: sends a group to defend a place | 5 of 127 |
| Soviet group: new ones arrive | Soviet group: their Morale settles | 6408 of 6408 |
| Soviet group: new ones arrive | Company: writes that it sees them | 62 of 6408 |
| Soviet group: new ones arrive | Platoon: loses men or Morale to them | 38 of 6408 |
| Soviet group: new ones arrive | Platoon: is attacked | 1 of 6408 |
| Soviet group: new ones arrive | Soviet group: their tanks shell someone | 66 of 6408 |
| Soviet group: new ones arrive | Soviet commander: a truck for them is loaded | 201 of 6408 |
| Soviet group: move | Soviet group: move on | 21330 of 27518 |
| Soviet group: move | Soviet group: lose men, tanks or Morale to Finns near them | 225 of 27518 |
| Soviet group: move | Soviet group: their tanks go on alone | 171 of 27518 |
| Soviet group: move | Soviet group: take a Strategic Point | 118 of 27518 |
| Soviet group: move | Soviet group: their anti-tank gun is lost | 28 of 27518 |
| Soviet group: move | Platoon: loses men or Morale when they come close | 1209 of 27518 |
| Soviet group: move | Platoon: is attacked where they are | 4340 of 27518 |
| Soviet group: move | Platoon: its leader falls | 334 of 27518 |
| Soviet group: move | Squad: its leader falls | 280 of 27518 |
| Branch General: the guns fire | Soviet commander: a truck is lost | 6 of 2190 |
| Company: an Order has brought it here | Soviet commander: a truck is lost | 15 of 1040 |
| Company: an Order has brought it here | Company: writes what it sees from there | 1019 of 1040 |
| Company: an Order has brought it here | Platoon: its leader tells the squads | 5 of 1040 |
| Company: an Order arrives | Company: goes no further, because it is thrown back | 172 of 1040 |
| Company: goes back | Company: goes no further, because it is thrown back | 150 of 319 |
| Platoon: a fight ends | Company: goes no further, because it is thrown back | 612 of 8100 |
| Company: goes back | Platoon: takes a Strategic Point there | 5 of 319 |
| Platoon: goes back to its post | Platoon: takes a Strategic Point there | 14 of 1868 |
| Company: goes back | Soviet commander: a truck is lost | 2 of 319 |
| Platoon: runs | Platoon: takes a Strategic Point that is empty | 13 of 737 |
| Platoon: gets supplies | Platoon: its leader asks for more | 7 of 22 |
| Platoon: attacks | Platoon: men run | 108 of 508 |
| Platoon: is attacked | Platoon: surrenders when it is surrounded | 43 of 7968 |
| Platoon: loses men | Platoon: surrenders when it is surrounded | 169 of 15649 |
| Platoon: loses men | Platoon: goes back | 94 of 15649 |
| Platoon: loses Morale | Platoon: goes back | 83 of 50329 |
| Platoon: is attacked | Platoon: goes back | 24 of 7968 |
| Platoon: attacks | Platoon: goes back | 1 of 508 |
| Platoon: sends a squad to help another | Squad: gives men for it | 1 of 1 |
| Soviet group: move | Platoon: attacks them where they are | 114 of 27518 |
| Soviet group: get supplies | Soviet group: have enough again | 1 of 12155 |
| Soviet group: tanks go on alone | Soviet group: they take a Strategic Point | 1 of 172 |
| Soviet group: tanks go on alone | Soviet group: their anti-tank gun is lost | 1 of 172 |
| Branch General: the War begins | Platoon: a radio breaks by itself | 14 of 31 |
| Soviet group: move | Platoon: men leave their line when they are too close | 395 of 27518 |
| Platoon: a fight ends | Platoon: its leader tells the squads | 4 of 8100 |
| Soviet group: move | Platoon: its anti-tank gun is lost | 24 of 27518 |
| Platoon: a fight ends | Soviet commander: a truck is lost to those who fought | 12 of 8100 |
| Platoon: new men fill it again | Platoon: takes a Strategic Point that is empty | 8 of 2297 |
| Soviet group: tanks go on alone | Branch General: a truck is lost | 3 of 172 |
| Soviet group: tanks go on alone | Soviet group: they move | 156 of 172 |
| Soviet group: tanks go on alone | Soviet group: they shell someone | 155 of 172 |
| Soviet group: tanks go on alone | Platoon: loses men or Morale to them | 21 of 172 |
| Soviet group: tanks go on alone | Squad: its men or Morale change | 23 of 172 |
| Soviet group: tanks go on alone | Platoon: its leader falls | 2 of 172 |
| Soviet group: tanks go on alone | Platoon: its anti-tank gun fires | 1 of 172 |
| Soviet group: tanks go on alone | Company: writes that it sees them | 89 of 172 |
