# Every link between the levels

What should lead to what, and whether it has in 33 battles. The "times" say how often something came of the cause, out of how often it happened. The rules are in [causes and effects](causes.md#every-expected-link).

This file is written by `cargo test --release -p simulation --test expected -- --ignored`.

## Without effect: 43

The cause happened, but nothing came of it.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: the guns fire | Squad: loses men or Morale to its own guns | 0 of 880 |
| Branch General: reads a Report | Company: no truck gets through | 0 of 42091 |
| Company: is still hungry or cold | Platoon: men fall sick | 0 of 16 |
| Platoon: is attacked | Company: runs short of rounds | 0 of 8250 |
| Platoon: attacks | Company: runs short of rounds | 0 of 646 |
| Platoon: takes a Strategic Point | Soviet commander: loses a depot | 0 of 83 |
| Platoon: a Runner takes an Order | Platoon: the Order is lost | 0 of 4 |
| Platoon: its leader tells a squad something | Platoon: the Runner falls and the Order is lost | 0 of 30 |
| Squad: runs | Squad: its leader's Standing falls | 0 of 19 |
| Squad: its leader writes a Report | Squad: the Report is lost | 0 of 617 |
| Branch General: the War begins | Squad: their Standing rises | 0 of 31 |
| Branch General: a day begins | Squad: their Standing rises | 0 of 105 |
| Squad: the player does a job | Squad: their Standing rises | 0 of 2 |
| Squad: the player runs from the enemy | Squad: their Standing falls | 0 of 4 |
| Squad: the player runs from the enemy | Platoon: punishes them | 0 of 4 |
| Soviet commander: the guns fire | Platoon: its leader falls | 0 of 217 |
| Soviet commander: a truck is lost | Soviet group: run short | 0 of 60 |
| Soviet group: take a Strategic Point | Company: no truck gets through | 0 of 138 |
| Soviet group: run short of food or winter equipment | Soviet group: are hungry or cold | 0 of 24 |
| Soviet group: run short | Soviet commander: a truck for them is loaded | 0 of 26 |
| Soviet group: attack | Soviet group: go over into the next Sector | 0 of 28492 |
| Branch General: the day ends | Branch General: punishes a Platoon Leader | 0 of 126 |
| Company: goes back | Soviet commander: a truck is lost | 0 of 338 |
| Platoon: another leader takes over | Platoon: the next one takes over from them | 0 of 48 |
| Platoon: another leader takes over | Platoon: men who were away are back | 0 of 48 |
| Branch General: the War begins | Company: reaches its first place | 0 of 31 |
| Soviet group: new ones arrive | Soviet group: a group joins another | 0 of 6794 |
| Soviet group: new ones arrive | Soviet group: take a Strategic Point | 0 of 6794 |
| Platoon: runs | Platoon: its leader tells the squads | 0 of 726 |
| Branch General: the War begins | Company: uses up the food and winter equipment it began with | 0 of 31 |
| Soviet group: new ones arrive | Soviet group: use up the food and winter equipment they came with | 0 of 6794 |
| Company: obeys once its commander is punished | Company: reaches the place | 0 of 5 |
| Company: obeys once its commander is punished | Platoon: is attacked where it was sent | 0 of 5 |
| Company: obeys once its commander is punished | Platoon: takes a Strategic Point | 0 of 5 |
| Company: obeys once its commander is punished | Platoon: its leader tells the squads | 0 of 5 |
| Company: obeys once its commander is punished | Company: passes it on to the player's platoon | 0 of 5 |
| Company: obeys once its commander is punished | Company: writes what it sees from there | 0 of 5 |
| Company: obeys once its commander is punished | Soviet commander: sends a group against it | 0 of 5 |
| Company: obeys once its commander is punished | Soviet commander: a truck is lost | 0 of 5 |
| Soviet group: tanks go on alone | Soviet commander: a truck for them is loaded | 0 of 113 |
| Soviet group: tanks go on alone | Platoon: its leader falls | 0 of 113 |
| Soviet group: tanks go on alone | Squad: its leader falls | 0 of 113 |
| Soviet group: tanks go on alone | Platoon: its anti-tank gun fires | 0 of 113 |

## Never happened: 5

The cause didn't happen in any of these battles.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Company: no truck gets through | Company: runs short | 0 of 0 |
| Company: runs short of rounds | Platoon: its fight ends another way | 0 of 0 |
| Soviet commander: loses a depot | Soviet commander: the trucks there are lost | 0 of 0 |
| Soviet group: are still hungry or cold | Soviet group: lose men or Morale | 0 of 0 |
| Soviet group: come from the next Sector | Soviet group: there are more men here | 0 of 0 |

## Working: 349

Something came of it at least once.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: sends an Order to a company | Company: the Order arrives | 995 of 1187 |
| Branch General: sends an Order to a company | Company: a Runner takes it, because nothing else gets there | 151 of 1187 |
| Branch General: sends an Order to a platoon | Platoon: the Order arrives | 91 of 95 |
| Branch General: sends an Order to a platoon | Platoon: a Runner takes it, because nothing else gets there | 2 of 95 |
| Branch General: calls for shells | Branch General: the guns fire | 844 of 845 |
| Branch General: the guns fire | Soviet group: lose men | 687 of 880 |
| Branch General: the guns fire | Soviet group: lose Morale | 710 of 880 |
| Branch General: the guns fire | Platoon: loses men or Morale to its own guns | 4 of 880 |
| Branch General: the guns fire | Branch General: a truck with new shells is loaded | 140 of 880 |
| Branch General: the guns get shells | Branch General: the guns fire | 141 of 705 |
| Branch General: sends engineers | Company: the engineers arrive | 266 of 327 |
| Branch General: sends engineers | Platoon: the engineers arrive | 56 of 327 |
| Branch General: sends a radio or its man | Company: the radio works again | 573 of 601 |
| Branch General: sends a radio or its man | Platoon: the radio works again | 18 of 601 |
| Branch General: sends the reserve | Platoon: new men arrive | 15 of 15 |
| Branch General: gives a company priority | Branch General: a truck for it is loaded | 61 of 73 |
| Branch General: removes or executes a commander | Company: every commander is more afraid | 40 of 41 |
| Branch General: removes or executes a commander | Company: commanders trust the Branch General less | 12 of 41 |
| Branch General: removes or executes a commander | Company: a Replacement takes over | 40 of 41 |
| Branch General: removes or executes a commander | Company: the company obeys what its commander refused | 5 of 41 |
| Branch General: executes a commander who did nothing wrong | Branch General: their own Standing falls | 4 of 6 |
| Branch General: reads a Report | Branch General: sends an Order | 611 of 42091 |
| Branch General: reads of enemies | Branch General: calls for shells | 832 of 13022 |
| Branch General: reads that a wire is cut | Branch General: sends engineers | 315 of 352 |
| Branch General: reads that a radio is lost | Branch General: sends a radio or its man | 589 of 795 |
| Branch General: reads that a company runs short | Branch General: gives it priority | 33 of 71 |
| Branch General: reads that a platoon needs help | Branch General: sends the reserve | 15 of 567 |
| Branch General: reads a Report | Branch General: a truck for that company is loaded | 1913 of 42091 |
| Branch General: reads a Report | Branch General: finds out that it was a lie | 3 of 42091 |
| Branch General: finds out about a lie | Platoon: its leader's Standing falls | 3 of 3 |
| Branch General: the day ends | Branch General: their Standing changes | 105 of 126 |
| Branch General: the day ends | Company: its commander's Trust changes | 105 of 126 |
| Branch General: the day ends | Company: its commander's Standing changes | 105 of 126 |
| Branch General: the day ends | Platoon: its leader's Standing changes | 7 of 126 |
| Branch General: the day ends | Squad: its leader's Standing changes | 5 of 126 |
| Branch General: the day ends | Branch General: a side wins | 21 of 126 |
| Branch General: the day ends | Branch General: the next day begins | 105 of 126 |
| Branch General: a side wins | Branch General: their Standing changes | 21 of 21 |
| Branch General: a day begins | Branch General: the depots are filled | 105 of 105 |
| Branch General: a day begins | Branch General: sends the day's Orders | 101 of 105 |
| Branch General: a day begins | Branch General: resets who has priority | 20 of 105 |
| Branch General: a day begins | Branch General: the day ends | 89 of 105 |
| Branch General: a day begins | Soviet commander: makes a plan | 105 of 105 |
| Branch General: a day begins | Platoon: its men trust their leader differently | 9 of 105 |
| Branch General: a day begins | Company: a radio breaks by itself | 87 of 105 |
| Branch General: a day begins | Platoon: a radio breaks by itself | 8 of 105 |
| Branch General: the depots are filled | Branch General: a truck is loaded | 89 of 105 |
| Branch General: loses a depot | Branch General: the trucks there are lost | 1 of 1 |
| Branch General: a truck is loaded | Company: gets supplies | 2165 of 2983 |
| Branch General: a truck is loaded | Branch General: the guns get shells | 705 of 2983 |
| Branch General: a truck is loaded | Branch General: the truck is lost | 52 of 2983 |
| Branch General: a truck is lost | Company: runs short | 2 of 56 |
| Branch General: the War begins | Soviet commander: makes a plan | 31 of 31 |
| Branch General: the War begins | Branch General: sends the first Orders | 20 of 31 |
| Company: an Order arrives | Company: reaches the place | 636 of 1116 |
| Company: an Order arrives | Company: its commander refuses | 23 of 1116 |
| Company: an Order arrives | Company: goes back | 273 of 1116 |
| Company: an Order arrives | Company: confirms it | 1086 of 1116 |
| Company: an Order for a Patrol arrives | Company: sends a Patrol | 65 of 72 |
| Company: an Order arrives | Platoon: attacks | 145 of 1116 |
| Company: an Order arrives | Platoon: is attacked where it was sent | 423 of 1116 |
| Company: an Order arrives | Platoon: takes a Strategic Point | 47 of 1116 |
| Company: an Order arrives | Company: passes it on to the player's platoon | 10 of 1116 |
| Company: passes on an Order | Platoon: the Order arrives | 8 of 11 |
| Company: passes on an Order | Platoon: a Runner takes it, because nothing else gets there | 2 of 11 |
| Company: a Runner takes an Order | Company: the Order arrives | 120 of 151 |
| Company: a Runner takes an Order | Company: the Order is lost | 26 of 151 |
| Company: its commander refuses | Company: the commander's Standing falls | 15 of 23 |
| Company: its commander refuses | Company: the company obeys once they are punished | 4 of 23 |
| Company: its commander lies | Company: the commander's Standing falls | 201 of 1271 |
| Company: goes back without an Order | Company: the commander's Standing falls | 193 of 296 |
| Company: its commander's Standing falls | Branch General: removes them | 23 of 206 |
| Company: goes back | Company: writes about it | 296 of 338 |
| Company: goes back | Company: reaches the place | 170 of 338 |
| Company: goes back | Platoon: is attacked where it went | 138 of 338 |
| Company: goes back | Company: tells the player's platoon to go back | 1 of 338 |
| Company: reaches a place | Company: writes about it | 809 of 809 |
| Company: writes a Report | Branch General: reads it | 41124 of 42271 |
| Company: writes a Report | Company: the Report is lost | 880 of 42271 |
| Company: sends a Runner with a Report | Platoon: loses a man for it | 495 of 42271 |
| Company: its commander trusts the Branch General less | Company: refuses an Order | 31 of 334 |
| Company: its commander's Trust changes | Platoon: its Morale at rest changes | 767 of 890 |
| Company: its commander is more afraid | Company: lies in a Report | 185 of 360 |
| Company: its commander is more afraid | Platoon: men run later, but more at once | 225 of 360 |
| Company: a wire is cut | Company: its Reports go by Runner | 277 of 327 |
| Company: a wire is cut | Company: its Orders come by Runner | 8 of 327 |
| Company: a wire is cut | Company: it is mended | 230 of 327 |
| Company: its radio is lost | Company: its Reports go by Runner | 655 of 761 |
| Company: its radio is lost | Company: its Orders come by Runner | 55 of 761 |
| Company: its radio is lost | Company: it works again | 139 of 761 |
| Company: engineers arrive | Company: the wire is mended | 170 of 266 |
| Company: engineers arrive | Company: a bunker is rebuilt | 83 of 266 |
| Company: engineers arrive | Company: they go back once nothing is left to repair | 248 of 266 |
| Company: a bunker is rebuilt | Company: the engineers go back | 61 of 248 |
| Company: the wire is mended | Company: the engineers go back | 97 of 231 |
| Company: sends a Patrol | Company: writes what it saw | 65 of 65 |
| Company: sends a Patrol | Company: raids Soviets who rest | 11 of 65 |
| Company: sends a Patrol | Company: the Patrol is caught | 10 of 65 |
| Company: sends a Patrol | Platoon: gives men for it, and gets them back | 65 of 65 |
| Company: its Patrol raids Soviets | Soviet group: lose men | 11 of 11 |
| Company: its Patrol raids Soviets | Soviet group: lose Morale | 11 of 11 |
| Company: its Patrol raids Soviets | Company: the Patrol is caught | 8 of 11 |
| Company: its Patrol raids Soviets or is caught | Company: writes about it | 21 of 21 |
| Company: its Patrol raids Soviets or is caught | Platoon: gets back those who are left | 20 of 21 |
| Company: gets supplies | Platoon: gets new men | 1175 of 2170 |
| Company: gets supplies | Platoon: the player's platoon gets new men | 15 of 2170 |
| Company: gets supplies | Company: has enough again | 31 of 2170 |
| Company: gets supplies | Company: runs short later | 31 of 2170 |
| Company: runs short | Company: asks for supplies | 53 of 70 |
| Company: runs short of food or winter equipment | Company: is hungry or cold | 4 of 70 |
| Company: runs short | Company: has enough again | 62 of 70 |
| Company: is hungry or cold | Platoon: loses Morale | 11 of 12 |
| Company: is fed and warm again | Platoon: gains Morale | 5 of 5 |
| Platoon: is attacked | Platoon: loses men | 6674 of 8250 |
| Platoon: is attacked | Platoon: loses Morale | 6493 of 8250 |
| Platoon: is attacked | Soviet group: lose men | 6904 of 8250 |
| Platoon: is attacked | Soviet group: lose tanks | 1150 of 8250 |
| Platoon: is attacked | Soviet group: lose Morale | 6857 of 8250 |
| Platoon: is attacked | Squad: loses men or Morale | 79 of 8250 |
| Platoon: is attacked | Squad: runs | 8 of 8250 |
| Platoon: is attacked | Platoon: a bunker is lost | 832 of 8250 |
| Platoon: is attacked | Company: a wire is cut | 327 of 8250 |
| Platoon: is attacked | Platoon: its own wire is cut | 17 of 8250 |
| Platoon: is attacked | Platoon: its radio is lost | 12 of 8250 |
| Platoon: is attacked | Platoon: its leader falls | 15 of 8250 |
| Platoon: is attacked | Platoon: the fight ends | 7527 of 8250 |
| Platoon: is attacked | Soviet group: their tanks shell it | 4373 of 8250 |
| Platoon: attacks | Soviet group: lose men or Morale | 419 of 646 |
| Platoon: attacks | Platoon: loses men or Morale | 616 of 646 |
| Platoon: attacks | Platoon: the fight ends | 629 of 646 |
| Platoon: attacks | Soviet group: run short of rounds | 1 of 646 |
| Platoon: is attacked | Soviet group: run short of rounds | 12 of 8250 |
| Platoon: loses men | Platoon: men run | 5911 of 16136 |
| Platoon: loses Morale | Platoon: men run | 13414 of 50236 |
| Platoon: loses Morale | Platoon: surrenders when it is surrounded | 346 of 50236 |
| Platoon: loses men | Company: goes back without an Order | 3100 of 16136 |
| Platoon: loses men | Company: its commander's Trust changes | 2631 of 16136 |
| Platoon: loses men | Company: writes how many | 9129 of 16136 |
| Platoon: loses men | Company: the radio or its man is lost | 3984 of 16136 |
| Platoon: loses men | Branch General: the day ends worse | 4510 of 16136 |
| Platoon: men run | Platoon: fewer are left to fight | 2555 of 3339 |
| Platoon: runs | Platoon: others in the company lose Morale | 602 of 726 |
| Platoon: runs | Platoon: the rest of the company runs | 61 of 726 |
| Platoon: runs | Company: writes about it | 719 of 726 |
| Platoon: runs | Platoon: goes back to its post when it is calm | 600 of 726 |
| Platoon: surrenders | Company: writes about it | 124 of 126 |
| Platoon: surrenders | Platoon: loses its men | 88 of 126 |
| Platoon: beats off an attack | Platoon: gains Morale | 4276 of 4277 |
| Platoon: beats off an attack | Soviet group: retreat | 4155 of 4277 |
| Platoon: beats off an attack | Soviet group: surrender when they are surrounded | 84 of 4277 |
| Platoon: beats off an attack | Soviet group: their tanks go on alone | 18 of 4277 |
| Platoon: beats off an attack | Soviet commander: plans something else | 1187 of 4277 |
| Platoon: a fight ends | Company: writes about it | 5776 of 8593 |
| Platoon: loses its position | Platoon: loses Morale | 696 of 2273 |
| Platoon: loses its position | Soviet group: gain Morale | 2261 of 2273 |
| Platoon: loses its position | Platoon: surrenders when it is surrounded | 77 of 2273 |
| Platoon: loses its position | Platoon: goes back to its post later | 1012 of 2273 |
| Platoon: strikes back at once | Platoon: the second fight ends | 436 of 453 |
| Platoon: goes back to its post | Platoon: is attacked there | 249 of 1979 |
| Platoon: loses a bunker | Platoon: the fight ends | 1021 of 1115 |
| Platoon: its anti-tank gun fires | Soviet group: lose tanks | 146 of 279 |
| Platoon: its anti-tank gun fires | Soviet group: lose men or Morale | 204 of 279 |
| Platoon: its anti-tank gun fires | Platoon: tanks destroy the gun | 22 of 279 |
| Platoon: takes a Strategic Point | Platoon: gains Morale | 83 of 83 |
| Platoon: takes a Strategic Point | Branch General: the depots get a different share | 55 of 83 |
| Platoon: takes a Strategic Point | Branch General: the day ends another way | 64 of 83 |
| Platoon: an Order arrives | Platoon: its leader tells the squads | 3 of 103 |
| Platoon: an Order arrives | Platoon: writes back | 87 of 103 |
| Platoon: an Order arrives | Platoon: goes back | 5 of 103 |
| Platoon: a Runner takes an Order | Platoon: the Order arrives | 4 of 4 |
| Platoon: writes a Report | Branch General: reads it | 945 of 1001 |
| Platoon: writes a Report | Platoon: the Report is lost | 15 of 1001 |
| Platoon: its leader lies | Platoon: the leader's Standing falls | 36 of 163 |
| Platoon: its leader's Standing falls | Branch General: punishes them | 3 of 4 |
| Platoon: its leader commands a squad | Squad: does it | 649 of 1637 |
| Platoon: its leader commands a squad | Squad: refuses | 476 of 1637 |
| Platoon: its leader praises or blames a squad | Platoon: the squads trust them differently | 68 of 336 |
| Platoon: the squads trust their leader less | Squad: refuses | 34 of 58 |
| Platoon: the squads trust their leader differently | Squad: its Morale changes | 72 of 77 |
| Platoon: its leader tells a squad something | Squad: the Order arrives | 26 of 30 |
| Platoon: sends a squad more men | Squad: gets them | 2 of 2 |
| Platoon: reads a squad's Report | Platoon: sends it more men | 2 of 616 |
| Platoon: its wire is cut | Platoon: its messages go by Runner | 47 of 70 |
| Platoon: its wire is cut | Platoon: it is mended | 55 of 70 |
| Platoon: its radio is lost | Platoon: its messages go by Runner | 25 of 33 |
| Platoon: its radio is lost | Platoon: it works again | 20 of 33 |
| Platoon: engineers arrive | Platoon: the wire is mended | 55 of 56 |
| Platoon: engineers arrive | Platoon: they go back once it is mended | 55 of 56 |
| Platoon: its leader falls | Platoon: a sergeant takes over | 25 of 38 |
| Platoon: its leader falls | Platoon: the player becomes another leader | 13 of 38 |
| Platoon: new men arrive | Platoon: there are more of them | 19 of 20 |
| Platoon: new men arrive | Squad: gets some of them | 18 of 20 |
| Platoon: goes back | Platoon: writes about it | 17 of 17 |
| Squad: loses men | Platoon: loses them too | 347 of 349 |
| Squad: loses Morale | Platoon: loses Morale too | 917 of 3357 |
| Squad: loses men or Morale | Squad: runs | 99 of 5538 |
| Squad: loses men or Morale | Platoon: goes back | 23 of 5538 |
| Squad: loses men or Morale | Platoon: writes about it | 141 of 5538 |
| Squad: runs | Platoon: fewer are left to fight | 18 of 19 |
| Squad: an Order arrives | Squad: its leader answers | 8 of 26 |
| Squad: its leader answers | Squad: their Standing changes | 33 of 126 |
| Squad: its leader writes a Report | Platoon: its leader reads it | 616 of 617 |
| Squad: its leader lies | Squad: their Standing falls | 8 of 81 |
| Squad: its leader's Standing falls | Platoon: punishes them | 2 of 2 |
| Squad: its leader falls | Squad: the player becomes another leader | 30 of 47 |
| Squad: its leader falls | Platoon: the player becomes the leader of a squad elsewhere | 17 of 47 |
| Squad: the player takes over there | Platoon: the player goes on in another platoon | 2 of 56 |
| Branch General: the War begins | Squad: its leader sends the player on a job | 3 of 31 |
| Branch General: a day begins | Squad: its leader sends the player on a job | 3 of 105 |
| Squad: the player lets a job be | Squad: their Standing falls | 1 of 73 |
| Squad: the player lets a job be | Platoon: punishes them | 10 of 73 |
| Squad: the player leaves the squad | Squad: their Standing falls | 11 of 443 |
| Squad: the player leaves the squad | Platoon: punishes them | 50 of 443 |
| Soviet commander: makes a plan | Soviet group: new ones arrive | 136 of 136 |
| Soviet commander: makes a plan | Soviet group: move | 105 of 136 |
| Soviet commander: makes a plan | Soviet commander: their guns fire | 29 of 136 |
| Soviet commander: makes a plan | Soviet commander: a truck with shells is loaded | 89 of 136 |
| Soviet commander: sends a group to defend a place | Soviet group: go there | 143 of 150 |
| Soviet commander: the guns get shells | Soviet commander: the guns fire | 28 of 660 |
| Soviet commander: the guns fire | Platoon: a wire is cut | 70 of 217 |
| Soviet commander: the guns fire | Squad: loses men or Morale | 70 of 217 |
| Soviet commander: the guns fire | Squad: its leader falls | 2 of 217 |
| Soviet commander: a truck is loaded | Soviet group: get supplies | 1016 of 1883 |
| Soviet commander: a truck is loaded | Soviet commander: the guns get shells | 660 of 1883 |
| Soviet commander: a truck is loaded | Soviet commander: the truck is lost | 48 of 1883 |
| Soviet group: new ones arrive | Soviet group: there are more men | 6794 of 6794 |
| Soviet group: new ones arrive | Soviet group: there are more tanks | 1969 of 6794 |
| Soviet group: new ones arrive | Soviet group: gather for an attack | 1414 of 6794 |
| Soviet group: gather | Soviet group: set out to attack | 5521 of 6134 |
| Soviet group: move | Company: writes that it sees them | 4579 of 28492 |
| Soviet group: attack | Platoon: is attacked | 4395 of 5623 |
| Soviet group: attack | Soviet group: take a Strategic Point | 87 of 5623 |
| Soviet group: move | Branch General: a truck is lost | 38 of 28492 |
| Soviet group: attack | Soviet group: hold what they took | 545 of 5623 |
| Soviet group: move | Platoon: its anti-tank gun fires | 275 of 28492 |
| Soviet group: move | Soviet group: their tanks shell someone | 2778 of 28492 |
| Soviet group: move | Soviet commander: a truck for them is loaded | 635 of 28492 |
| Soviet group: move | Soviet group: a group joins another | 1523 of 28492 |
| Soviet group: move | Company: meets them on a Patrol | 12 of 28492 |
| Soviet group: move | Squad: loses men or Morale to them | 1142 of 28492 |
| Soviet group: move | Squad: runs | 99 of 28492 |
| Soviet group: hold a place | Platoon: attacks them | 82 of 650 |
| Soviet group: lose men or Morale | Platoon: the fight ends | 18151 of 36164 |
| Soviet group: lose men or Morale | Soviet group: retreat | 2765 of 36164 |
| Soviet group: retreat | Soviet group: wait until they are calm | 1351 of 5584 |
| Soviet group: retreat | Soviet group: leave | 3945 of 5584 |
| Soviet group: wait | Soviet group: gather again | 4720 of 6512 |
| Soviet group: one group joins another | Soviet group: their men and tanks change groups | 873 of 886 |
| Soviet group: one group joins another | Soviet group: the group with nobody left leaves | 23 of 886 |
| Soviet group: tanks go on alone | Soviet group: they change groups | 113 of 113 |
| Soviet group: surrender | Soviet group: lose their men | 88 of 88 |
| Soviet group: their tanks shell a platoon | Platoon: loses men | 952 of 20339 |
| Soviet group: their tanks shell a platoon | Platoon: loses Morale | 15042 of 20339 |
| Soviet group: their tanks shell a platoon | Squad: loses men or Morale | 23 of 20339 |
| Soviet group: take a Strategic Point | Soviet group: gain Morale | 135 of 138 |
| Soviet group: take a Strategic Point | Branch General: the depots get a different share | 51 of 138 |
| Soviet group: take a Strategic Point | Branch General: loses a depot | 1 of 138 |
| Soviet group: take a Strategic Point | Branch General: the day ends another way | 94 of 138 |
| Soviet group: get supplies | Soviet group: run short later | 13 of 13661 |
| Soviet group: run short of rounds | Platoon: the fight ends another way | 2 of 2 |
| Branch General: the War begins | Platoon: its Morale settles | 31 of 31 |
| Branch General: the War begins | Squad: its Morale settles | 16 of 31 |
| Branch General: the War begins | Company: writes for the first time | 31 of 31 |
| Branch General: the War begins | Company: a radio breaks by itself | 28 of 31 |
| Branch General: the War begins | Platoon: its leader tells the squads | 3 of 31 |
| Branch General: the day ends | Platoon: its leader punishes a Squad Leader | 8 of 126 |
| Company: writes a Report | Company: writes again when nothing new has happened | 18727 of 42271 |
| Company: goes back | Platoon: those who ran come back to it | 109 of 338 |
| Company: goes back | Platoon: its leader tells the squads | 1 of 338 |
| Platoon: gains Morale | Platoon: goes back to its post | 1966 of 20776 |
| Platoon: loses men | Platoon: the radio or its man is lost | 238 of 16136 |
| Platoon: is attacked | Platoon: gains Morale while it holds | 477 of 8250 |
| Platoon: is attacked | Platoon: men run | 1696 of 8250 |
| Platoon: is attacked | Squad: its leader falls | 16 of 8250 |
| Platoon: is attacked | Platoon: its leader tells the squads | 6 of 8250 |
| Platoon: attacks | Soviet group: their tanks shell it | 312 of 646 |
| Platoon: a fight ends | Platoon: its Morale settles | 5434 of 8593 |
| Platoon: a fight ends | Soviet group: their Morale settles, and some are left behind | 3681 of 8593 |
| Platoon: a fight ends | Platoon: is attacked again | 780 of 8593 |
| Platoon: a fight ends | Platoon: takes a Strategic Point | 24 of 8593 |
| Platoon: a fight ends | Platoon: goes back to its post | 1257 of 8593 |
| Platoon: a fight ends | Soviet commander: sends a group against it | 122 of 8593 |
| Platoon: a fight ends | Soviet commander: calls for shells | 688 of 8593 |
| Platoon: a fight ends | Soviet commander: a truck for that group is loaded | 562 of 8593 |
| Platoon: a fight ends | Soviet group: their tanks shell someone else | 241 of 8593 |
| Platoon: surrenders | Platoon: others in the company lose Morale | 65 of 126 |
| Platoon: another leader takes over | Squad: gets another leader too | 17 of 48 |
| Squad: loses men or Morale, or recovers | Platoon: so does the platoon | 2250 of 5538 |
| Squad: its leader lies | Platoon: punishes them | 17 of 81 |
| Squad: its leader answers an Order | Platoon: punishes them | 18 of 126 |
| Company: an Order has brought it here | Soviet commander: sends a group against it | 25 of 1116 |
| Soviet commander: makes a plan | Soviet commander: sends a group to defend a place | 5 of 136 |
| Soviet group: new ones arrive | Soviet group: their Morale settles | 6794 of 6794 |
| Soviet group: new ones arrive | Company: writes that it sees them | 71 of 6794 |
| Soviet group: new ones arrive | Platoon: loses men or Morale to them | 33 of 6794 |
| Soviet group: new ones arrive | Platoon: is attacked | 14 of 6794 |
| Soviet group: new ones arrive | Soviet group: their tanks shell someone | 74 of 6794 |
| Soviet group: new ones arrive | Soviet commander: a truck for them is loaded | 202 of 6794 |
| Soviet group: move | Soviet group: move on | 21933 of 28492 |
| Soviet group: move | Soviet group: lose men, tanks or Morale to Finns near them | 153 of 28492 |
| Soviet group: move | Soviet group: their tanks go on alone | 113 of 28492 |
| Soviet group: move | Soviet group: take a Strategic Point | 129 of 28492 |
| Soviet group: move | Soviet group: their anti-tank gun is lost | 25 of 28492 |
| Soviet group: move | Platoon: loses men or Morale when they come close | 1320 of 28492 |
| Soviet group: move | Platoon: is attacked where they are | 4559 of 28492 |
| Soviet group: move | Platoon: its leader falls | 201 of 28492 |
| Soviet group: move | Squad: its leader falls | 292 of 28492 |
| Branch General: the guns fire | Soviet commander: a truck is lost | 9 of 880 |
| Company: an Order has brought it here | Soviet commander: a truck is lost | 22 of 1116 |
| Company: an Order has brought it here | Company: writes what it sees from there | 1094 of 1116 |
| Company: an Order has brought it here | Platoon: its leader tells the squads | 3 of 1116 |
| Branch General: sends an Order to a company | Company: the Order is lost | 1 of 1187 |
| Company: an Order arrives | Company: goes no further, because it is thrown back | 226 of 1116 |
| Company: goes back | Company: goes no further, because it is thrown back | 160 of 338 |
| Platoon: a fight ends | Company: goes no further, because it is thrown back | 721 of 8593 |
| Company: goes back | Platoon: takes a Strategic Point there | 2 of 338 |
| Platoon: goes back to its post | Platoon: takes a Strategic Point there | 7 of 1979 |
| Platoon: goes back to its post | Platoon: attacks | 2 of 1979 |
| Platoon: goes back to its post | Soviet commander: a truck is lost | 2 of 1979 |
| Platoon: runs | Platoon: takes a Strategic Point that is empty | 8 of 726 |
| Platoon: gets supplies | Platoon: its leader asks for more | 7 of 20 |
| Platoon: attacks | Platoon: men run | 118 of 646 |
| Platoon: is attacked | Platoon: surrenders when it is surrounded | 44 of 8250 |
| Platoon: loses men | Platoon: surrenders when it is surrounded | 184 of 16136 |
| Platoon: loses men | Platoon: goes back | 45 of 16136 |
| Platoon: loses Morale | Platoon: goes back | 48 of 50236 |
| Platoon: is attacked | Platoon: goes back | 15 of 8250 |
| Platoon: attacks | Platoon: goes back | 2 of 646 |
| Platoon: sends a squad to help another | Squad: gives men for it | 2 of 2 |
| Soviet group: lose men or Morale | Soviet group: surrender when they are surrounded | 26 of 36164 |
| Soviet group: move | Platoon: attacks them where they are | 148 of 28492 |
| Soviet group: get supplies | Soviet group: have enough again | 1 of 13661 |
| Soviet group: tanks go on alone | Soviet group: they take a Strategic Point | 1 of 113 |
| Soviet group: tanks go on alone | Soviet group: their anti-tank gun is lost | 2 of 113 |
| Branch General: the War begins | Platoon: a radio breaks by itself | 12 of 31 |
| Soviet group: move | Platoon: men leave their line when they are too close | 288 of 28492 |
| Platoon: a fight ends | Platoon: its leader tells the squads | 3 of 8593 |
| Soviet group: move | Platoon: its anti-tank gun is lost | 11 of 28492 |
| Platoon: a fight ends | Soviet commander: a truck is lost to those who fought | 1 of 8593 |
| Platoon: new men fill it again | Platoon: takes a Strategic Point that is empty | 2 of 2359 |
| Company: obeys once its commander is punished | Company: goes back | 1 of 5 |
| Company: obeys once its commander is punished | Platoon: attacks | 1 of 5 |
| Company: obeys once its commander is punished | Company: goes no further, because it is thrown back | 1 of 5 |
| Soviet group: tanks go on alone | Branch General: a truck is lost | 4 of 113 |
| Soviet group: tanks go on alone | Soviet group: they move | 106 of 113 |
| Soviet group: tanks go on alone | Soviet group: they shell someone | 107 of 113 |
| Soviet group: tanks go on alone | Platoon: loses men or Morale to them | 14 of 113 |
| Soviet group: tanks go on alone | Squad: its men or Morale change | 14 of 113 |
| Soviet group: tanks go on alone | Company: writes that it sees them | 66 of 113 |
