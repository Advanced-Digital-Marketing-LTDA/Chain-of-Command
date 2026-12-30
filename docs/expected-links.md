# Every link between the levels

What should lead to what, and whether it has in 30 battles. The "times" say how often something came of the cause, out of how often it happened. The rules are in [causes and effects](causes.md#every-expected-link).

This file is written by `cargo test --release -p simulation --test expected -- --ignored`.

## Without effect: 10

The cause happened, but nothing came of it.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: the guns fire | Squad: loses men or Morale to its own guns | 0 of 836 |
| Company: is hungry or cold | Platoon: men fall sick | 0 of 12 |
| Platoon: is attacked | Company: runs short of rounds | 0 of 7954 |
| Platoon: takes a Strategic Point | Soviet commander: loses a depot | 0 of 86 |
| Squad: runs | Squad: its leader's Standing falls | 0 of 38 |
| Soviet commander: a truck is lost | Soviet group: run short | 0 of 61 |
| Soviet group: take a Strategic Point | Company: no truck gets through | 0 of 140 |
| Soviet group: run short of food or winter equipment | Soviet group: are hungry or cold | 0 of 24 |
| Soviet group: run short | Soviet commander: a truck for them is loaded | 0 of 25 |
| Soviet group: attack | Soviet group: go over into the next Sector | 0 of 26933 |

## Never happened: 5

The cause didn't happen in any of these battles.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Company: no truck gets through | Company: runs short | 0 of 0 |
| Company: runs short of rounds | Platoon: its fight ends another way | 0 of 0 |
| Soviet commander: loses a depot | Soviet commander: the trucks there are lost | 0 of 0 |
| Soviet group: are hungry or cold | Soviet group: lose men or Morale | 0 of 0 |
| Soviet group: come from the next Sector | Soviet group: there are more men here | 0 of 0 |

## Working: 333

Something came of it at least once.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: sends an Order to a company | Company: the Order arrives | 973 of 1167 |
| Branch General: sends an Order to a company | Company: a Runner takes it, because nothing else gets there | 151 of 1167 |
| Branch General: sends an Order to a platoon | Platoon: the Order arrives | 68 of 78 |
| Branch General: sends an Order to a platoon | Platoon: a Runner takes it, because nothing else gets there | 8 of 78 |
| Branch General: calls for shells | Branch General: the guns fire | 799 of 800 |
| Branch General: the guns fire | Soviet group: lose men | 648 of 836 |
| Branch General: the guns fire | Soviet group: lose Morale | 671 of 836 |
| Branch General: the guns fire | Platoon: loses men or Morale to its own guns | 4 of 836 |
| Branch General: the guns fire | Branch General: a truck with new shells is loaded | 139 of 836 |
| Branch General: the guns get shells | Branch General: the guns fire | 139 of 684 |
| Branch General: sends engineers | Company: the engineers arrive | 254 of 309 |
| Branch General: sends engineers | Platoon: the engineers arrive | 50 of 309 |
| Branch General: sends a radio or its man | Company: the radio works again | 556 of 581 |
| Branch General: sends a radio or its man | Platoon: the radio works again | 16 of 581 |
| Branch General: sends the reserve | Platoon: new men arrive | 15 of 15 |
| Branch General: gives a company priority | Branch General: a truck for it is loaded | 61 of 73 |
| Branch General: removes or executes a commander | Company: every commander is more afraid | 39 of 40 |
| Branch General: removes or executes a commander | Company: commanders trust the Branch General less | 12 of 40 |
| Branch General: removes or executes a commander | Company: a Replacement takes over | 40 of 40 |
| Branch General: removes or executes a commander | Company: the company obeys what its commander refused | 5 of 40 |
| Branch General: executes a commander who did nothing wrong | Branch General: their own Standing falls | 4 of 6 |
| Branch General: reads a Report | Branch General: sends an Order | 581 of 40029 |
| Branch General: reads of enemies | Branch General: calls for shells | 787 of 12358 |
| Branch General: reads that a wire is cut | Branch General: sends engineers | 297 of 329 |
| Branch General: reads that a radio is lost | Branch General: sends a radio or its man | 569 of 772 |
| Branch General: reads that a company runs short | Branch General: gives it priority | 33 of 66 |
| Branch General: reads that a platoon needs help | Branch General: sends the reserve | 15 of 561 |
| Branch General: reads a Report | Branch General: a truck for that company is loaded | 1818 of 40029 |
| Branch General: reads a Report | Branch General: finds out that it was a lie | 3 of 40029 |
| Branch General: finds out about a lie | Platoon: its leader's Standing falls | 3 of 3 |
| Branch General: the day ends | Branch General: their Standing changes | 99 of 120 |
| Branch General: the day ends | Company: its commander's Trust changes | 99 of 120 |
| Branch General: the day ends | Company: its commander's Standing changes | 99 of 120 |
| Branch General: the day ends | Platoon: its leader's Standing changes | 11 of 120 |
| Branch General: the day ends | Squad: its leader's Standing changes | 10 of 120 |
| Branch General: the day ends | Branch General: a side wins | 21 of 120 |
| Branch General: the day ends | Branch General: the next day begins | 99 of 120 |
| Branch General: a side wins | Branch General: their Standing changes | 21 of 21 |
| Branch General: a day begins | Branch General: the depots are filled | 99 of 99 |
| Branch General: a day begins | Branch General: sends the day's Orders | 96 of 99 |
| Branch General: a day begins | Branch General: resets who has priority | 20 of 99 |
| Branch General: a day begins | Branch General: the day ends | 86 of 99 |
| Branch General: a day begins | Soviet commander: makes a plan | 99 of 99 |
| Branch General: a day begins | Platoon: its men trust their leader differently | 12 of 99 |
| Branch General: a day begins | Company: a radio breaks by itself | 84 of 99 |
| Branch General: a day begins | Platoon: a radio breaks by itself | 5 of 99 |
| Branch General: the depots are filled | Branch General: a truck is loaded | 86 of 99 |
| Branch General: loses a depot | Branch General: the trucks there are lost | 1 of 1 |
| Branch General: a truck is loaded | Company: gets supplies | 2075 of 2865 |
| Branch General: a truck is loaded | Branch General: the guns get shells | 684 of 2865 |
| Branch General: a truck is loaded | Branch General: the truck is lost | 52 of 2865 |
| Branch General: a truck is lost | Company: runs short | 2 of 56 |
| Branch General: the War begins | Soviet commander: makes a plan | 28 of 28 |
| Branch General: the War begins | Branch General: sends the first Orders | 17 of 28 |
| Company: an Order arrives | Company: reaches the place | 620 of 1094 |
| Company: an Order arrives | Company: its commander refuses | 21 of 1094 |
| Company: an Order arrives | Company: goes back | 272 of 1094 |
| Company: an Order arrives | Company: confirms it | 1064 of 1094 |
| Company: an Order for a Patrol arrives | Company: sends a Patrol | 65 of 72 |
| Company: an Order arrives | Platoon: attacks | 145 of 1094 |
| Company: an Order arrives | Platoon: is attacked where it was sent | 415 of 1094 |
| Company: an Order arrives | Platoon: takes a Strategic Point | 49 of 1094 |
| Company: an Order arrives | Company: passes it on to the player's platoon | 13 of 1094 |
| Company: passes on an Order | Platoon: the Order arrives | 12 of 16 |
| Company: passes on an Order | Platoon: a Runner takes it, because nothing else gets there | 4 of 16 |
| Company: a Runner takes an Order | Company: the Order arrives | 120 of 151 |
| Company: a Runner takes an Order | Company: the Order is lost | 26 of 151 |
| Company: its commander refuses | Company: the commander's Standing falls | 13 of 21 |
| Company: its commander refuses | Company: the company obeys once they are punished | 4 of 21 |
| Company: its commander lies | Company: the commander's Standing falls | 201 of 1271 |
| Company: goes back without an Order | Company: the commander's Standing falls | 197 of 300 |
| Company: its commander's Standing falls | Branch General: removes them | 22 of 208 |
| Company: goes back | Company: writes about it | 300 of 342 |
| Company: goes back | Company: reaches the place | 173 of 342 |
| Company: goes back | Platoon: is attacked where it went | 145 of 342 |
| Company: goes back | Company: tells the player's platoon to go back | 3 of 342 |
| Company: reaches a place | Company: writes about it | 796 of 796 |
| Company: writes a Report | Branch General: reads it | 39132 of 40272 |
| Company: writes a Report | Company: the Report is lost | 866 of 40272 |
| Company: sends a Runner with a Report | Platoon: loses a man for it | 494 of 40272 |
| Company: its commander trusts the Branch General less | Company: refuses an Order | 30 of 332 |
| Company: its commander's Trust changes | Platoon: its Morale at rest changes | 745 of 851 |
| Company: its commander is more afraid | Company: lies in a Report | 185 of 351 |
| Company: its commander is more afraid | Platoon: men run later, but more at once | 225 of 351 |
| Company: a wire is cut | Company: its Reports go by Runner | 263 of 311 |
| Company: a wire is cut | Company: its Orders come by Runner | 9 of 311 |
| Company: a wire is cut | Company: it is mended | 217 of 311 |
| Company: its radio is lost | Company: its Reports go by Runner | 635 of 733 |
| Company: its radio is lost | Company: its Orders come by Runner | 55 of 733 |
| Company: its radio is lost | Company: it works again | 128 of 733 |
| Company: engineers arrive | Company: the wire is mended | 160 of 254 |
| Company: engineers arrive | Company: a bunker is rebuilt | 71 of 254 |
| Company: engineers arrive | Company: they go back once nothing is left to repair | 243 of 254 |
| Company: a bunker is rebuilt | Company: the engineers go back | 57 of 234 |
| Company: the wire is mended | Company: the engineers go back | 97 of 218 |
| Company: sends a Patrol | Company: writes what it saw | 65 of 65 |
| Company: sends a Patrol | Company: raids Soviets who rest | 11 of 65 |
| Company: sends a Patrol | Company: the Patrol is caught | 10 of 65 |
| Company: sends a Patrol | Platoon: gives men for it, and gets them back | 65 of 65 |
| Company: its Patrol raids Soviets | Soviet group: lose men | 11 of 11 |
| Company: its Patrol raids Soviets | Soviet group: lose Morale | 11 of 11 |
| Company: its Patrol raids Soviets | Company: the Patrol is caught | 8 of 11 |
| Company: its Patrol raids Soviets or is caught | Company: writes about it | 21 of 21 |
| Company: its Patrol raids Soviets or is caught | Platoon: gets back those who are left | 20 of 21 |
| Company: gets supplies | Platoon: gets new men | 1149 of 2080 |
| Company: gets supplies | Platoon: the player's platoon gets new men | 15 of 2080 |
| Company: gets supplies | Company: has enough again | 31 of 2080 |
| Company: gets supplies | Company: runs short later | 31 of 2080 |
| Company: runs short | Company: asks for supplies | 53 of 70 |
| Company: runs short of food or winter equipment | Company: is hungry or cold | 4 of 70 |
| Company: runs short | Company: has enough again | 62 of 70 |
| Company: is hungry or cold | Platoon: loses Morale | 11 of 12 |
| Company: is fed and warm again | Platoon: gains Morale | 5 of 5 |
| Platoon: is attacked | Platoon: loses men | 6411 of 7954 |
| Platoon: is attacked | Platoon: loses Morale | 6256 of 7954 |
| Platoon: is attacked | Soviet group: lose men | 6569 of 7954 |
| Platoon: is attacked | Soviet group: lose tanks | 1063 of 7954 |
| Platoon: is attacked | Soviet group: lose Morale | 6521 of 7954 |
| Platoon: is attacked | Squad: loses men or Morale | 56 of 7954 |
| Platoon: is attacked | Squad: runs | 10 of 7954 |
| Platoon: is attacked | Platoon: a bunker is lost | 799 of 7954 |
| Platoon: is attacked | Company: a wire is cut | 311 of 7954 |
| Platoon: is attacked | Platoon: its own wire is cut | 9 of 7954 |
| Platoon: is attacked | Platoon: its radio is lost | 12 of 7954 |
| Platoon: is attacked | Platoon: its leader falls | 16 of 7954 |
| Platoon: is attacked | Platoon: the fight ends | 7275 of 7954 |
| Platoon: is attacked | Soviet group: their tanks shell it | 4193 of 7954 |
| Platoon: attacks | Soviet group: lose men or Morale | 419 of 645 |
| Platoon: attacks | Platoon: loses men or Morale | 616 of 645 |
| Platoon: attacks | Platoon: the fight ends | 629 of 645 |
| Platoon: loses men | Platoon: men run | 6015 of 15798 |
| Platoon: loses Morale | Platoon: men run | 13628 of 49122 |
| Platoon: loses Morale | Platoon: surrenders when it is surrounded | 351 of 49122 |
| Platoon: loses men | Company: goes back without an Order | 3151 of 15798 |
| Platoon: loses men | Company: its commander's Trust changes | 2423 of 15798 |
| Platoon: loses men | Company: writes how many | 8861 of 15798 |
| Platoon: loses men | Company: the radio or its man is lost | 3772 of 15798 |
| Platoon: loses men | Branch General: the day ends worse | 4133 of 15798 |
| Platoon: men run | Platoon: fewer are left to fight | 2565 of 3349 |
| Platoon: runs | Platoon: others in the company lose Morale | 607 of 731 |
| Platoon: runs | Platoon: the rest of the company runs | 62 of 731 |
| Platoon: runs | Company: writes about it | 725 of 731 |
| Platoon: runs | Platoon: goes back to its post when it is calm | 605 of 731 |
| Platoon: surrenders | Company: writes about it | 127 of 129 |
| Platoon: surrenders | Platoon: loses its men | 90 of 129 |
| Platoon: beats off an attack | Platoon: gains Morale | 4006 of 4008 |
| Platoon: beats off an attack | Soviet group: retreat | 3885 of 4008 |
| Platoon: beats off an attack | Soviet group: surrender when they are surrounded | 84 of 4008 |
| Platoon: beats off an attack | Soviet group: their tanks go on alone | 13 of 4008 |
| Platoon: beats off an attack | Soviet commander: plans something else | 1115 of 4008 |
| Platoon: a fight ends | Company: writes about it | 5535 of 8345 |
| Platoon: loses its position | Platoon: loses Morale | 666 of 2237 |
| Platoon: loses its position | Soviet group: gain Morale | 2226 of 2237 |
| Platoon: loses its position | Platoon: surrenders when it is surrounded | 79 of 2237 |
| Platoon: loses its position | Platoon: goes back to its post later | 986 of 2237 |
| Platoon: strikes back at once | Platoon: the second fight ends | 440 of 457 |
| Platoon: goes back to its post | Platoon: is attacked there | 255 of 1965 |
| Platoon: loses a bunker | Platoon: the fight ends | 996 of 1082 |
| Platoon: its anti-tank gun fires | Soviet group: lose tanks | 127 of 276 |
| Platoon: its anti-tank gun fires | Soviet group: lose men or Morale | 195 of 276 |
| Platoon: its anti-tank gun fires | Platoon: tanks destroy the gun | 21 of 276 |
| Platoon: takes a Strategic Point | Platoon: gains Morale | 85 of 86 |
| Platoon: takes a Strategic Point | Branch General: the depots get a different share | 56 of 86 |
| Platoon: takes a Strategic Point | Branch General: the day ends another way | 65 of 86 |
| Platoon: an Order arrives | Platoon: its leader tells the squads | 17 of 88 |
| Platoon: an Order arrives | Platoon: writes back | 77 of 88 |
| Platoon: an Order arrives | Platoon: goes back | 5 of 88 |
| Platoon: a Runner takes an Order | Platoon: the Order arrives | 8 of 12 |
| Platoon: a Runner takes an Order | Platoon: the Order is lost | 3 of 12 |
| Platoon: writes a Report | Branch General: reads it | 875 of 897 |
| Platoon: writes a Report | Platoon: the Report is lost | 7 of 897 |
| Platoon: its leader lies | Platoon: the leader's Standing falls | 36 of 137 |
| Platoon: its leader's Standing falls | Branch General: punishes them | 4 of 5 |
| Platoon: its leader commands a squad | Squad: does it | 681 of 1625 |
| Platoon: its leader commands a squad | Squad: refuses | 430 of 1625 |
| Platoon: its leader praises or blames a squad | Platoon: the squads trust them differently | 76 of 322 |
| Platoon: the squads trust their leader less | Squad: refuses | 35 of 65 |
| Platoon: the squads trust their leader differently | Squad: its Morale changes | 82 of 88 |
| Platoon: its leader tells a squad something | Squad: the Order arrives | 44 of 51 |
| Platoon: its leader tells a squad something | Platoon: the Runner falls and the Order is lost | 3 of 51 |
| Platoon: sends a squad more men | Squad: gets them | 1 of 1 |
| Platoon: reads a squad's Report | Platoon: sends it more men | 1 of 617 |
| Platoon: its wire is cut | Platoon: its messages go by Runner | 25 of 57 |
| Platoon: its wire is cut | Platoon: it is mended | 50 of 57 |
| Platoon: its radio is lost | Platoon: its messages go by Runner | 18 of 28 |
| Platoon: its radio is lost | Platoon: it works again | 16 of 28 |
| Platoon: engineers arrive | Platoon: the wire is mended | 50 of 50 |
| Platoon: engineers arrive | Platoon: they go back once it is mended | 50 of 50 |
| Platoon: its leader falls | Platoon: a sergeant takes over | 22 of 37 |
| Platoon: its leader falls | Platoon: the player becomes another leader | 15 of 37 |
| Platoon: new men arrive | Platoon: there are more of them | 23 of 23 |
| Platoon: new men arrive | Squad: gets some of them | 23 of 23 |
| Platoon: goes back | Platoon: writes about it | 6 of 9 |
| Squad: loses men | Platoon: loses them too | 277 of 279 |
| Squad: loses Morale | Platoon: loses Morale too | 758 of 2273 |
| Squad: loses men or Morale | Squad: runs | 257 of 3995 |
| Squad: loses men or Morale | Platoon: goes back | 3 of 3995 |
| Squad: loses men or Morale | Platoon: writes about it | 78 of 3995 |
| Squad: runs | Platoon: fewer are left to fight | 36 of 38 |
| Squad: an Order arrives | Squad: its leader answers | 17 of 44 |
| Squad: its leader answers | Squad: their Standing changes | 72 of 132 |
| Squad: its leader writes a Report | Platoon: its leader reads it | 617 of 618 |
| Squad: its leader writes a Report | Squad: the Report is lost | 1 of 618 |
| Squad: its leader lies | Squad: their Standing falls | 17 of 89 |
| Squad: its leader's Standing falls | Platoon: punishes them | 3 of 3 |
| Squad: its leader falls | Squad: the player becomes another leader | 9 of 10 |
| Squad: its leader falls | Platoon: the player becomes the leader of a squad elsewhere | 1 of 10 |
| Soviet commander: makes a plan | Soviet group: new ones arrive | 127 of 127 |
| Soviet commander: makes a plan | Soviet group: move | 99 of 127 |
| Soviet commander: makes a plan | Soviet commander: their guns fire | 26 of 127 |
| Soviet commander: makes a plan | Soviet commander: a truck with shells is loaded | 86 of 127 |
| Soviet commander: sends a group to defend a place | Soviet group: go there | 143 of 150 |
| Soviet commander: the guns get shells | Soviet commander: the guns fire | 29 of 635 |
| Soviet commander: the guns fire | Platoon: a wire is cut | 57 of 188 |
| Soviet commander: the guns fire | Squad: loses men or Morale | 55 of 188 |
| Soviet commander: a truck is loaded | Soviet group: get supplies | 953 of 1802 |
| Soviet commander: a truck is loaded | Soviet commander: the guns get shells | 635 of 1802 |
| Soviet commander: a truck is loaded | Soviet commander: the truck is lost | 49 of 1802 |
| Soviet group: new ones arrive | Soviet group: there are more men | 6312 of 6312 |
| Soviet group: new ones arrive | Soviet group: there are more tanks | 1895 of 6312 |
| Soviet group: new ones arrive | Soviet group: gather for an attack | 1264 of 6312 |
| Soviet group: gather | Soviet group: set out to attack | 5208 of 5804 |
| Soviet group: move | Company: writes that it sees them | 4350 of 26933 |
| Soviet group: attack | Platoon: is attacked | 4113 of 5310 |
| Soviet group: attack | Soviet group: take a Strategic Point | 90 of 5310 |
| Soviet group: attack | Branch General: a truck is lost | 14 of 5310 |
| Soviet group: attack | Soviet group: hold what they took | 539 of 5310 |
| Soviet group: move | Platoon: its anti-tank gun fires | 271 of 26933 |
| Soviet group: move | Soviet group: their tanks shell someone | 2589 of 26933 |
| Soviet group: move | Soviet commander: a truck for them is loaded | 622 of 26933 |
| Soviet group: move | Soviet group: a group joins another | 1467 of 26933 |
| Soviet group: move | Company: meets them on a Patrol | 12 of 26933 |
| Soviet group: move | Squad: loses men or Morale to them | 791 of 26933 |
| Soviet group: move | Squad: runs | 61 of 26933 |
| Soviet group: hold a place | Platoon: attacks them | 82 of 640 |
| Soviet group: lose men or Morale | Platoon: the fight ends | 17594 of 34720 |
| Soviet group: lose men or Morale | Soviet group: retreat | 2708 of 34720 |
| Soviet group: retreat | Soviet group: wait until they are calm | 1332 of 5290 |
| Soviet group: retreat | Soviet group: leave | 3651 of 5290 |
| Soviet group: wait | Soviet group: gather again | 4540 of 6195 |
| Soviet group: one group joins another | Soviet group: their men and tanks change groups | 843 of 856 |
| Soviet group: tanks go on alone | Soviet group: they change groups | 111 of 111 |
| Soviet group: surrender | Soviet group: lose their men | 89 of 89 |
| Soviet group: their tanks shell a platoon | Platoon: loses men | 951 of 19663 |
| Soviet group: their tanks shell a platoon | Platoon: loses Morale | 15073 of 19663 |
| Soviet group: their tanks shell a platoon | Squad: loses men or Morale | 35 of 19663 |
| Soviet group: take a Strategic Point | Soviet group: gain Morale | 137 of 140 |
| Soviet group: take a Strategic Point | Branch General: the depots get a different share | 50 of 140 |
| Soviet group: take a Strategic Point | Branch General: loses a depot | 1 of 140 |
| Soviet group: take a Strategic Point | Branch General: the day ends another way | 93 of 140 |
| Soviet group: get supplies | Soviet group: run short later | 13 of 13150 |
| Soviet group: run short of rounds | Platoon: the fight ends another way | 1 of 1 |
| Branch General: the War begins | Platoon: its Morale settles | 28 of 28 |
| Branch General: the War begins | Squad: its Morale settles | 13 of 28 |
| Branch General: the War begins | Company: writes for the first time | 28 of 28 |
| Branch General: the War begins | Company: a radio breaks by itself | 25 of 28 |
| Branch General: the War begins | Platoon: its leader tells the squads | 6 of 28 |
| Branch General: the day ends | Branch General: punishes a Platoon Leader | 1 of 120 |
| Branch General: the day ends | Platoon: its leader punishes a Squad Leader | 1 of 120 |
| Company: writes a Report | Company: writes again when nothing new has happened | 17704 of 40272 |
| Company: goes back | Platoon: those who ran come back to it | 116 of 342 |
| Company: goes back | Platoon: its leader tells the squads | 2 of 342 |
| Platoon: gains Morale | Platoon: goes back to its post | 1947 of 19769 |
| Platoon: loses men | Platoon: the radio or its man is lost | 224 of 15798 |
| Platoon: is attacked | Platoon: gains Morale while it holds | 331 of 7954 |
| Platoon: is attacked | Platoon: men run | 1716 of 7954 |
| Platoon: is attacked | Squad: its leader falls | 5 of 7954 |
| Platoon: is attacked | Platoon: its leader tells the squads | 4 of 7954 |
| Platoon: attacks | Soviet group: their tanks shell it | 312 of 645 |
| Platoon: a fight ends | Platoon: its Morale settles | 5140 of 8345 |
| Platoon: a fight ends | Soviet group: their Morale settles, and some are left behind | 3662 of 8345 |
| Platoon: a fight ends | Platoon: is attacked again | 772 of 8345 |
| Platoon: a fight ends | Platoon: takes a Strategic Point | 23 of 8345 |
| Platoon: a fight ends | Platoon: goes back to its post | 1231 of 8345 |
| Platoon: a fight ends | Soviet commander: sends a group against it | 122 of 8345 |
| Platoon: a fight ends | Soviet commander: calls for shells | 626 of 8345 |
| Platoon: a fight ends | Soviet commander: a truck for that group is loaded | 516 of 8345 |
| Platoon: a fight ends | Soviet group: their tanks shell someone else | 241 of 8345 |
| Platoon: surrenders | Platoon: others in the company lose Morale | 65 of 129 |
| Platoon: another leader takes over | Squad: gets another leader too | 1 of 30 |
| Squad: loses men or Morale, or recovers | Platoon: so does the platoon | 1787 of 3995 |
| Squad: its leader lies | Platoon: punishes them | 9 of 89 |
| Squad: its leader answers an Order | Platoon: punishes them | 3 of 132 |
| Company: an Order has brought it here | Soviet commander: sends a group against it | 25 of 1094 |
| Soviet commander: makes a plan | Soviet commander: sends a group to defend a place | 5 of 127 |
| Soviet group: new ones arrive | Soviet group: their Morale settles | 6312 of 6312 |
| Soviet group: new ones arrive | Company: writes that it sees them | 71 of 6312 |
| Soviet group: new ones arrive | Platoon: loses men or Morale to them | 33 of 6312 |
| Soviet group: new ones arrive | Platoon: is attacked | 14 of 6312 |
| Soviet group: new ones arrive | Soviet group: their tanks shell someone | 74 of 6312 |
| Soviet group: new ones arrive | Soviet commander: a truck for them is loaded | 182 of 6312 |
| Soviet group: move | Soviet group: move on | 20847 of 26933 |
| Soviet group: move | Soviet group: lose men, tanks or Morale to Finns near them | 133 of 26933 |
| Soviet group: move | Soviet group: their tanks go on alone | 111 of 26933 |
| Soviet group: move | Soviet group: take a Strategic Point | 131 of 26933 |
| Soviet group: move | Soviet group: their anti-tank gun is lost | 22 of 26933 |
| Soviet group: move | Platoon: loses men or Morale when they come close | 1224 of 26933 |
| Soviet group: move | Platoon: is attacked where they are | 4274 of 26933 |
| Soviet group: move | Platoon: its leader falls | 202 of 26933 |
| Soviet group: move | Squad: its leader falls | 149 of 26933 |
| Branch General: the guns fire | Soviet commander: a truck is lost | 10 of 836 |
| Company: an Order has brought it here | Soviet commander: a truck is lost | 22 of 1094 |
| Company: an Order has brought it here | Company: writes what it sees from there | 1072 of 1094 |
| Company: an Order has brought it here | Platoon: its leader tells the squads | 10 of 1094 |
| Branch General: sends an Order to a company | Company: the Order is lost | 1 of 1167 |
| Company: an Order arrives | Company: goes no further, because it is thrown back | 220 of 1094 |
| Company: goes back | Company: goes no further, because it is thrown back | 160 of 342 |
| Platoon: a fight ends | Company: goes no further, because it is thrown back | 711 of 8345 |
| Company: goes back | Platoon: takes a Strategic Point there | 3 of 342 |
| Platoon: goes back to its post | Platoon: takes a Strategic Point there | 8 of 1965 |
| Platoon: goes back to its post | Platoon: attacks | 2 of 1965 |
| Platoon: goes back to its post | Soviet commander: a truck is lost | 2 of 1965 |
| Platoon: runs | Platoon: takes a Strategic Point that is empty | 1 of 731 |
| Platoon: gets supplies | Platoon: its leader asks for more | 7 of 23 |
| Platoon: attacks | Platoon: men run | 118 of 645 |
| Platoon: is attacked | Platoon: surrenders when it is surrounded | 45 of 7954 |
| Platoon: loses men | Platoon: surrenders when it is surrounded | 188 of 15798 |
| Platoon: loses men | Platoon: goes back | 43 of 15798 |
| Platoon: loses Morale | Platoon: goes back | 39 of 49122 |
| Platoon: is attacked | Platoon: goes back | 6 of 7954 |
| Platoon: sends a squad to help another | Squad: gives men for it | 1 of 1 |
| Soviet group: lose men or Morale | Soviet group: surrender when they are surrounded | 38 of 34720 |
| Soviet group: move | Platoon: attacks them where they are | 147 of 26933 |
| Soviet group: get supplies | Soviet group: have enough again | 1 of 13150 |
| Soviet group: tanks go on alone | Soviet group: they take a Strategic Point | 1 of 111 |
| Soviet group: tanks go on alone | Soviet group: their anti-tank gun is lost | 2 of 111 |
| Branch General: the War begins | Platoon: a radio breaks by itself | 10 of 28 |
| Platoon: another leader takes over | Platoon: the next one takes over from them | 1 of 30 |
| Soviet group: move | Platoon: leaves its line when they are too close | 1 of 26933 |
| Soviet group: tanks go on alone | Soviet group: they move | 102 of 111 |
| Soviet group: tanks go on alone | Soviet group: they shell someone | 107 of 111 |
| Soviet group: tanks go on alone | Platoon: loses men or Morale to them | 12 of 111 |
| Soviet group: tanks go on alone | Company: writes that it sees them | 67 of 111 |
