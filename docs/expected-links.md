# Every link between the levels

What should lead to what, and whether it has in 30 battles. The "times" say how often something came of the cause, out of how often it happened. The rules are in [causes and effects](causes.md#every-expected-link).

This file is written by `cargo test --release -p simulation --test expected -- --ignored`.

## Without effect: 13

The cause happened, but nothing came of it.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: the guns fire | Squad: loses men or Morale to its own guns | 0 of 836 |
| Company: is hungry or cold | Platoon: men fall sick | 0 of 12 |
| Platoon: is attacked | Company: runs short of rounds | 0 of 7938 |
| Platoon: takes a Strategic Point | Soviet commander: loses a depot | 0 of 86 |
| Squad: runs | Squad: its leader's Standing falls | 0 of 27 |
| Soviet commander: a truck is lost | Soviet group: run short | 0 of 60 |
| Soviet group: take a Strategic Point | Company: no truck gets through | 0 of 141 |
| Soviet group: run short of food or winter equipment | Soviet group: are hungry or cold | 0 of 24 |
| Soviet group: run short | Soviet commander: a truck for them is loaded | 0 of 25 |
| Soviet group: attack | Soviet group: go over into the next Sector | 0 of 27057 |
| Platoon: another leader takes over | Platoon: the next one takes over from them | 0 of 35 |
| Soviet group: move | Platoon: leaves its line when they are too close | 0 of 27057 |
| Branch General: the War begins | Company: reaches its first place | 0 of 28 |

## Never happened: 5

The cause didn't happen in any of these battles.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Company: no truck gets through | Company: runs short | 0 of 0 |
| Company: runs short of rounds | Platoon: its fight ends another way | 0 of 0 |
| Soviet commander: loses a depot | Soviet commander: the trucks there are lost | 0 of 0 |
| Soviet group: are hungry or cold | Soviet group: lose men or Morale | 0 of 0 |
| Soviet group: come from the next Sector | Soviet group: there are more men here | 0 of 0 |

## Working: 334

Something came of it at least once.

| What happens | What should come of it | Times |
| --- | --- | --- |
| Branch General: sends an Order to a company | Company: the Order arrives | 986 of 1175 |
| Branch General: sends an Order to a company | Company: a Runner takes it, because nothing else gets there | 154 of 1175 |
| Branch General: sends an Order to a platoon | Platoon: the Order arrives | 69 of 72 |
| Branch General: sends an Order to a platoon | Platoon: a Runner takes it, because nothing else gets there | 3 of 72 |
| Branch General: calls for shells | Branch General: the guns fire | 801 of 802 |
| Branch General: the guns fire | Soviet group: lose men | 648 of 836 |
| Branch General: the guns fire | Soviet group: lose Morale | 668 of 836 |
| Branch General: the guns fire | Platoon: loses men or Morale to its own guns | 4 of 836 |
| Branch General: the guns fire | Branch General: a truck with new shells is loaded | 136 of 836 |
| Branch General: the guns get shells | Branch General: the guns fire | 139 of 681 |
| Branch General: sends engineers | Company: the engineers arrive | 256 of 309 |
| Branch General: sends engineers | Platoon: the engineers arrive | 48 of 309 |
| Branch General: sends a radio or its man | Company: the radio works again | 558 of 579 |
| Branch General: sends a radio or its man | Platoon: the radio works again | 11 of 579 |
| Branch General: sends the reserve | Platoon: new men arrive | 10 of 12 |
| Branch General: gives a company priority | Branch General: a truck for it is loaded | 61 of 73 |
| Branch General: removes or executes a commander | Company: every commander is more afraid | 39 of 40 |
| Branch General: removes or executes a commander | Company: commanders trust the Branch General less | 12 of 40 |
| Branch General: removes or executes a commander | Company: a Replacement takes over | 40 of 40 |
| Branch General: removes or executes a commander | Company: the company obeys what its commander refused | 5 of 40 |
| Branch General: executes a commander who did nothing wrong | Branch General: their own Standing falls | 4 of 6 |
| Branch General: reads a Report | Branch General: sends an Order | 590 of 39994 |
| Branch General: reads of enemies | Branch General: calls for shells | 789 of 12330 |
| Branch General: reads that a wire is cut | Branch General: sends engineers | 297 of 335 |
| Branch General: reads that a radio is lost | Branch General: sends a radio or its man | 567 of 776 |
| Branch General: reads that a company runs short | Branch General: gives it priority | 33 of 73 |
| Branch General: reads that a platoon needs help | Branch General: sends the reserve | 12 of 573 |
| Branch General: reads a Report | Branch General: a truck for that company is loaded | 1824 of 39994 |
| Branch General: reads a Report | Branch General: finds out that it was a lie | 5 of 39994 |
| Branch General: finds out about a lie | Platoon: its leader's Standing falls | 1 of 5 |
| Branch General: the day ends | Branch General: their Standing changes | 99 of 120 |
| Branch General: the day ends | Company: its commander's Trust changes | 99 of 120 |
| Branch General: the day ends | Company: its commander's Standing changes | 99 of 120 |
| Branch General: the day ends | Platoon: its leader's Standing changes | 10 of 120 |
| Branch General: the day ends | Squad: its leader's Standing changes | 9 of 120 |
| Branch General: the day ends | Branch General: a side wins | 21 of 120 |
| Branch General: the day ends | Branch General: the next day begins | 99 of 120 |
| Branch General: a side wins | Branch General: their Standing changes | 21 of 21 |
| Branch General: a day begins | Branch General: the depots are filled | 99 of 99 |
| Branch General: a day begins | Branch General: sends the day's Orders | 96 of 99 |
| Branch General: a day begins | Branch General: resets who has priority | 20 of 99 |
| Branch General: a day begins | Branch General: the day ends | 86 of 99 |
| Branch General: a day begins | Soviet commander: makes a plan | 99 of 99 |
| Branch General: a day begins | Platoon: its men trust their leader differently | 9 of 99 |
| Branch General: a day begins | Company: a radio breaks by itself | 84 of 99 |
| Branch General: a day begins | Platoon: a radio breaks by itself | 7 of 99 |
| Branch General: the depots are filled | Branch General: a truck is loaded | 86 of 99 |
| Branch General: loses a depot | Branch General: the trucks there are lost | 1 of 1 |
| Branch General: a truck is loaded | Company: gets supplies | 2079 of 2870 |
| Branch General: a truck is loaded | Branch General: the guns get shells | 681 of 2870 |
| Branch General: a truck is loaded | Branch General: the truck is lost | 50 of 2870 |
| Branch General: a truck is lost | Company: runs short | 2 of 54 |
| Branch General: the War begins | Soviet commander: makes a plan | 28 of 28 |
| Branch General: the War begins | Branch General: sends the first Orders | 17 of 28 |
| Company: an Order arrives | Company: reaches the place | 634 of 1109 |
| Company: an Order arrives | Company: its commander refuses | 21 of 1109 |
| Company: an Order arrives | Company: goes back | 274 of 1109 |
| Company: an Order arrives | Company: confirms it | 1079 of 1109 |
| Company: an Order for a Patrol arrives | Company: sends a Patrol | 68 of 75 |
| Company: an Order arrives | Platoon: attacks | 146 of 1109 |
| Company: an Order arrives | Platoon: is attacked where it was sent | 421 of 1109 |
| Company: an Order arrives | Platoon: takes a Strategic Point | 50 of 1109 |
| Company: an Order arrives | Company: passes it on to the player's platoon | 10 of 1109 |
| Company: passes on an Order | Platoon: the Order arrives | 12 of 14 |
| Company: passes on an Order | Platoon: a Runner takes it, because nothing else gets there | 1 of 14 |
| Company: a Runner takes an Order | Company: the Order arrives | 122 of 154 |
| Company: a Runner takes an Order | Company: the Order is lost | 27 of 154 |
| Company: its commander refuses | Company: the commander's Standing falls | 13 of 21 |
| Company: its commander refuses | Company: the company obeys once they are punished | 4 of 21 |
| Company: its commander lies | Company: the commander's Standing falls | 201 of 1271 |
| Company: goes back without an Order | Company: the commander's Standing falls | 199 of 302 |
| Company: its commander's Standing falls | Branch General: removes them | 22 of 210 |
| Company: goes back | Company: writes about it | 302 of 344 |
| Company: goes back | Company: reaches the place | 176 of 344 |
| Company: goes back | Platoon: is attacked where it went | 147 of 344 |
| Company: goes back | Company: tells the player's platoon to go back | 4 of 344 |
| Company: reaches a place | Company: writes about it | 813 of 813 |
| Company: writes a Report | Branch General: reads it | 39059 of 40211 |
| Company: writes a Report | Company: the Report is lost | 888 of 40211 |
| Company: sends a Runner with a Report | Platoon: loses a man for it | 501 of 40211 |
| Company: its commander trusts the Branch General less | Company: refuses an Order | 30 of 332 |
| Company: its commander's Trust changes | Platoon: its Morale at rest changes | 747 of 848 |
| Company: its commander is more afraid | Company: lies in a Report | 185 of 351 |
| Company: its commander is more afraid | Platoon: men run later, but more at once | 225 of 351 |
| Company: a wire is cut | Company: its Reports go by Runner | 264 of 318 |
| Company: a wire is cut | Company: its Orders come by Runner | 8 of 318 |
| Company: a wire is cut | Company: it is mended | 220 of 318 |
| Company: its radio is lost | Company: its Reports go by Runner | 639 of 734 |
| Company: its radio is lost | Company: its Orders come by Runner | 57 of 734 |
| Company: its radio is lost | Company: it works again | 127 of 734 |
| Company: engineers arrive | Company: the wire is mended | 159 of 256 |
| Company: engineers arrive | Company: a bunker is rebuilt | 78 of 256 |
| Company: engineers arrive | Company: they go back once nothing is left to repair | 240 of 256 |
| Company: a bunker is rebuilt | Company: the engineers go back | 58 of 246 |
| Company: the wire is mended | Company: the engineers go back | 91 of 221 |
| Company: sends a Patrol | Company: writes what it saw | 68 of 68 |
| Company: sends a Patrol | Company: raids Soviets who rest | 12 of 68 |
| Company: sends a Patrol | Company: the Patrol is caught | 11 of 68 |
| Company: sends a Patrol | Platoon: gives men for it, and gets them back | 68 of 68 |
| Company: its Patrol raids Soviets | Soviet group: lose men | 12 of 12 |
| Company: its Patrol raids Soviets | Soviet group: lose Morale | 12 of 12 |
| Company: its Patrol raids Soviets | Company: the Patrol is caught | 9 of 12 |
| Company: its Patrol raids Soviets or is caught | Company: writes about it | 23 of 23 |
| Company: its Patrol raids Soviets or is caught | Platoon: gets back those who are left | 22 of 23 |
| Company: gets supplies | Platoon: gets new men | 1153 of 2084 |
| Company: gets supplies | Platoon: the player's platoon gets new men | 9 of 2084 |
| Company: gets supplies | Company: has enough again | 31 of 2084 |
| Company: gets supplies | Company: runs short later | 31 of 2084 |
| Company: runs short | Company: asks for supplies | 53 of 70 |
| Company: runs short of food or winter equipment | Company: is hungry or cold | 4 of 70 |
| Company: runs short | Company: has enough again | 62 of 70 |
| Company: is hungry or cold | Platoon: loses Morale | 11 of 12 |
| Company: is fed and warm again | Platoon: gains Morale | 5 of 5 |
| Platoon: is attacked | Platoon: loses men | 6408 of 7938 |
| Platoon: is attacked | Platoon: loses Morale | 6265 of 7938 |
| Platoon: is attacked | Soviet group: lose men | 6563 of 7938 |
| Platoon: is attacked | Soviet group: lose tanks | 1075 of 7938 |
| Platoon: is attacked | Soviet group: lose Morale | 6521 of 7938 |
| Platoon: is attacked | Squad: loses men or Morale | 75 of 7938 |
| Platoon: is attacked | Squad: runs | 14 of 7938 |
| Platoon: is attacked | Platoon: a bunker is lost | 786 of 7938 |
| Platoon: is attacked | Company: a wire is cut | 318 of 7938 |
| Platoon: is attacked | Platoon: its own wire is cut | 15 of 7938 |
| Platoon: is attacked | Platoon: its radio is lost | 9 of 7938 |
| Platoon: is attacked | Platoon: its leader falls | 16 of 7938 |
| Platoon: is attacked | Platoon: the fight ends | 7265 of 7938 |
| Platoon: is attacked | Soviet group: their tanks shell it | 4212 of 7938 |
| Platoon: attacks | Soviet group: lose men or Morale | 418 of 645 |
| Platoon: attacks | Platoon: loses men or Morale | 616 of 645 |
| Platoon: attacks | Platoon: the fight ends | 628 of 645 |
| Platoon: loses men | Platoon: men run | 5935 of 15822 |
| Platoon: loses Morale | Platoon: men run | 13454 of 49159 |
| Platoon: loses Morale | Platoon: surrenders when it is surrounded | 346 of 49159 |
| Platoon: loses men | Company: goes back without an Order | 3162 of 15822 |
| Platoon: loses men | Company: its commander's Trust changes | 2455 of 15822 |
| Platoon: loses men | Company: writes how many | 8693 of 15822 |
| Platoon: loses men | Company: the radio or its man is lost | 3774 of 15822 |
| Platoon: loses men | Branch General: the day ends worse | 4174 of 15822 |
| Platoon: men run | Platoon: fewer are left to fight | 2574 of 3341 |
| Platoon: runs | Platoon: others in the company lose Morale | 591 of 711 |
| Platoon: runs | Platoon: the rest of the company runs | 60 of 711 |
| Platoon: runs | Company: writes about it | 706 of 711 |
| Platoon: runs | Platoon: goes back to its post when it is calm | 587 of 711 |
| Platoon: surrenders | Company: writes about it | 121 of 123 |
| Platoon: surrenders | Platoon: loses its men | 84 of 123 |
| Platoon: beats off an attack | Platoon: gains Morale | 3979 of 3980 |
| Platoon: beats off an attack | Soviet group: retreat | 3856 of 3980 |
| Platoon: beats off an attack | Soviet group: surrender when they are surrounded | 86 of 3980 |
| Platoon: beats off an attack | Soviet group: their tanks go on alone | 21 of 3980 |
| Platoon: beats off an attack | Soviet commander: plans something else | 1115 of 3980 |
| Platoon: a fight ends | Company: writes about it | 5469 of 8322 |
| Platoon: loses its position | Platoon: loses Morale | 659 of 2239 |
| Platoon: loses its position | Soviet group: gain Morale | 2227 of 2239 |
| Platoon: loses its position | Platoon: surrenders when it is surrounded | 74 of 2239 |
| Platoon: loses its position | Platoon: goes back to its post later | 981 of 2239 |
| Platoon: strikes back at once | Platoon: the second fight ends | 428 of 444 |
| Platoon: goes back to its post | Platoon: is attacked there | 250 of 1938 |
| Platoon: loses a bunker | Platoon: the fight ends | 958 of 1050 |
| Platoon: its anti-tank gun fires | Soviet group: lose tanks | 129 of 263 |
| Platoon: its anti-tank gun fires | Soviet group: lose men or Morale | 188 of 263 |
| Platoon: its anti-tank gun fires | Platoon: tanks destroy the gun | 20 of 263 |
| Platoon: takes a Strategic Point | Platoon: gains Morale | 86 of 86 |
| Platoon: takes a Strategic Point | Branch General: the depots get a different share | 56 of 86 |
| Platoon: takes a Strategic Point | Branch General: the day ends another way | 65 of 86 |
| Platoon: an Order arrives | Platoon: its leader tells the squads | 10 of 84 |
| Platoon: an Order arrives | Platoon: writes back | 73 of 84 |
| Platoon: an Order arrives | Platoon: goes back | 3 of 84 |
| Platoon: a Runner takes an Order | Platoon: the Order arrives | 3 of 4 |
| Platoon: a Runner takes an Order | Platoon: the Order is lost | 1 of 4 |
| Platoon: writes a Report | Branch General: reads it | 913 of 947 |
| Platoon: writes a Report | Platoon: the Report is lost | 11 of 947 |
| Platoon: its leader lies | Platoon: the leader's Standing falls | 12 of 170 |
| Platoon: its leader's Standing falls | Branch General: punishes them | 4 of 5 |
| Platoon: its leader commands a squad | Squad: does it | 647 of 1655 |
| Platoon: its leader commands a squad | Squad: refuses | 470 of 1655 |
| Platoon: its leader praises or blames a squad | Platoon: the squads trust them differently | 71 of 336 |
| Platoon: the squads trust their leader less | Squad: refuses | 30 of 60 |
| Platoon: the squads trust their leader differently | Squad: its Morale changes | 74 of 80 |
| Platoon: its leader tells a squad something | Squad: the Order arrives | 26 of 27 |
| Platoon: its leader tells a squad something | Platoon: the Runner falls and the Order is lost | 1 of 27 |
| Platoon: sends a squad more men | Squad: gets them | 1 of 1 |
| Platoon: reads a squad's Report | Platoon: sends it more men | 1 of 607 |
| Platoon: its wire is cut | Platoon: its messages go by Runner | 29 of 57 |
| Platoon: its wire is cut | Platoon: it is mended | 47 of 57 |
| Platoon: its radio is lost | Platoon: its messages go by Runner | 18 of 24 |
| Platoon: its radio is lost | Platoon: it works again | 12 of 24 |
| Platoon: engineers arrive | Platoon: the wire is mended | 47 of 48 |
| Platoon: engineers arrive | Platoon: they go back once it is mended | 48 of 48 |
| Platoon: its leader falls | Platoon: a sergeant takes over | 5 of 24 |
| Platoon: its leader falls | Platoon: the player becomes another leader | 19 of 24 |
| Platoon: new men arrive | Platoon: there are more of them | 15 of 15 |
| Platoon: new men arrive | Squad: gets some of them | 15 of 15 |
| Platoon: goes back | Platoon: writes about it | 7 of 9 |
| Squad: loses men | Platoon: loses them too | 298 of 299 |
| Squad: loses Morale | Platoon: loses Morale too | 842 of 2758 |
| Squad: loses men or Morale | Squad: runs | 208 of 4565 |
| Squad: loses men or Morale | Platoon: goes back | 7 of 4565 |
| Squad: loses men or Morale | Platoon: writes about it | 104 of 4565 |
| Squad: runs | Platoon: fewer are left to fight | 25 of 27 |
| Squad: an Order arrives | Squad: its leader answers | 11 of 26 |
| Squad: its leader answers | Squad: their Standing changes | 57 of 132 |
| Squad: its leader writes a Report | Platoon: its leader reads it | 607 of 611 |
| Squad: its leader writes a Report | Squad: the Report is lost | 4 of 611 |
| Squad: its leader lies | Squad: their Standing falls | 18 of 98 |
| Squad: its leader's Standing falls | Platoon: punishes them | 2 of 2 |
| Squad: its leader falls | Squad: the player becomes another leader | 8 of 11 |
| Squad: its leader falls | Platoon: the player becomes the leader of a squad elsewhere | 3 of 11 |
| Soviet commander: makes a plan | Soviet group: new ones arrive | 127 of 127 |
| Soviet commander: makes a plan | Soviet group: move | 99 of 127 |
| Soviet commander: makes a plan | Soviet commander: their guns fire | 25 of 127 |
| Soviet commander: makes a plan | Soviet commander: a truck with shells is loaded | 86 of 127 |
| Soviet commander: sends a group to defend a place | Soviet group: go there | 143 of 150 |
| Soviet commander: the guns get shells | Soviet commander: the guns fire | 23 of 634 |
| Soviet commander: the guns fire | Platoon: a wire is cut | 57 of 189 |
| Soviet commander: the guns fire | Squad: loses men or Morale | 58 of 189 |
| Soviet commander: a truck is loaded | Soviet group: get supplies | 983 of 1840 |
| Soviet commander: a truck is loaded | Soviet commander: the guns get shells | 634 of 1840 |
| Soviet commander: a truck is loaded | Soviet commander: the truck is lost | 48 of 1840 |
| Soviet group: new ones arrive | Soviet group: there are more men | 6307 of 6307 |
| Soviet group: new ones arrive | Soviet group: there are more tanks | 1882 of 6307 |
| Soviet group: new ones arrive | Soviet group: gather for an attack | 1264 of 6307 |
| Soviet group: gather | Soviet group: set out to attack | 5203 of 5802 |
| Soviet group: move | Company: writes that it sees them | 4282 of 27057 |
| Soviet group: attack | Platoon: is attacked | 4095 of 5305 |
| Soviet group: attack | Soviet group: take a Strategic Point | 88 of 5305 |
| Soviet group: attack | Branch General: a truck is lost | 14 of 5305 |
| Soviet group: attack | Soviet group: hold what they took | 557 of 5305 |
| Soviet group: move | Platoon: its anti-tank gun fires | 259 of 27057 |
| Soviet group: move | Soviet group: their tanks shell someone | 2669 of 27057 |
| Soviet group: move | Soviet commander: a truck for them is loaded | 654 of 27057 |
| Soviet group: move | Soviet group: a group joins another | 1495 of 27057 |
| Soviet group: move | Company: meets them on a Patrol | 13 of 27057 |
| Soviet group: move | Squad: loses men or Morale to them | 928 of 27057 |
| Soviet group: move | Squad: runs | 108 of 27057 |
| Soviet group: hold a place | Platoon: attacks them | 82 of 675 |
| Soviet group: lose men or Morale | Platoon: the fight ends | 17617 of 34905 |
| Soviet group: lose men or Morale | Soviet group: retreat | 2795 of 34905 |
| Soviet group: retreat | Soviet group: wait until they are calm | 1383 of 5332 |
| Soviet group: retreat | Soviet group: leave | 3654 of 5332 |
| Soviet group: wait | Soviet group: gather again | 4538 of 6245 |
| Soviet group: one group joins another | Soviet group: their men and tanks change groups | 859 of 872 |
| Soviet group: tanks go on alone | Soviet group: they change groups | 127 of 127 |
| Soviet group: surrender | Soviet group: lose their men | 90 of 90 |
| Soviet group: their tanks shell a platoon | Platoon: loses men | 955 of 20105 |
| Soviet group: their tanks shell a platoon | Platoon: loses Morale | 14990 of 20105 |
| Soviet group: their tanks shell a platoon | Squad: loses men or Morale | 53 of 20105 |
| Soviet group: take a Strategic Point | Soviet group: gain Morale | 137 of 141 |
| Soviet group: take a Strategic Point | Branch General: the depots get a different share | 51 of 141 |
| Soviet group: take a Strategic Point | Branch General: loses a depot | 1 of 141 |
| Soviet group: take a Strategic Point | Branch General: the day ends another way | 94 of 141 |
| Soviet group: get supplies | Soviet group: run short later | 13 of 13295 |
| Soviet group: run short of rounds | Platoon: the fight ends another way | 1 of 1 |
| Branch General: the War begins | Platoon: its Morale settles | 28 of 28 |
| Branch General: the War begins | Squad: its Morale settles | 13 of 28 |
| Branch General: the War begins | Company: writes for the first time | 28 of 28 |
| Branch General: the War begins | Company: a radio breaks by itself | 25 of 28 |
| Branch General: the War begins | Platoon: its leader tells the squads | 4 of 28 |
| Branch General: the day ends | Branch General: punishes a Platoon Leader | 4 of 120 |
| Branch General: the day ends | Platoon: its leader punishes a Squad Leader | 2 of 120 |
| Company: writes a Report | Company: writes again when nothing new has happened | 17711 of 40211 |
| Company: goes back | Platoon: those who ran come back to it | 112 of 344 |
| Company: goes back | Platoon: its leader tells the squads | 1 of 344 |
| Platoon: gains Morale | Platoon: goes back to its post | 1920 of 19585 |
| Platoon: loses men | Platoon: the radio or its man is lost | 150 of 15822 |
| Platoon: is attacked | Platoon: gains Morale while it holds | 362 of 7938 |
| Platoon: is attacked | Platoon: men run | 1703 of 7938 |
| Platoon: is attacked | Squad: its leader falls | 8 of 7938 |
| Platoon: is attacked | Platoon: its leader tells the squads | 2 of 7938 |
| Platoon: attacks | Soviet group: their tanks shell it | 311 of 645 |
| Platoon: a fight ends | Platoon: its Morale settles | 5101 of 8322 |
| Platoon: a fight ends | Soviet group: their Morale settles, and some are left behind | 3693 of 8322 |
| Platoon: a fight ends | Platoon: is attacked again | 764 of 8322 |
| Platoon: a fight ends | Platoon: takes a Strategic Point | 24 of 8322 |
| Platoon: a fight ends | Platoon: goes back to its post | 1226 of 8322 |
| Platoon: a fight ends | Soviet commander: sends a group against it | 122 of 8322 |
| Platoon: a fight ends | Soviet commander: calls for shells | 617 of 8322 |
| Platoon: a fight ends | Soviet commander: a truck for that group is loaded | 521 of 8322 |
| Platoon: a fight ends | Soviet group: their tanks shell someone else | 240 of 8322 |
| Platoon: surrenders | Platoon: others in the company lose Morale | 62 of 123 |
| Platoon: another leader takes over | Squad: gets another leader too | 3 of 35 |
| Squad: loses men or Morale, or recovers | Platoon: so does the platoon | 1950 of 4565 |
| Squad: its leader lies | Platoon: punishes them | 8 of 98 |
| Squad: its leader answers an Order | Platoon: punishes them | 10 of 132 |
| Company: an Order has brought it here | Soviet commander: sends a group against it | 25 of 1109 |
| Soviet commander: makes a plan | Soviet commander: sends a group to defend a place | 5 of 127 |
| Soviet group: new ones arrive | Soviet group: their Morale settles | 6307 of 6307 |
| Soviet group: new ones arrive | Company: writes that it sees them | 71 of 6307 |
| Soviet group: new ones arrive | Platoon: loses men or Morale to them | 33 of 6307 |
| Soviet group: new ones arrive | Platoon: is attacked | 14 of 6307 |
| Soviet group: new ones arrive | Soviet group: their tanks shell someone | 74 of 6307 |
| Soviet group: new ones arrive | Soviet commander: a truck for them is loaded | 183 of 6307 |
| Soviet group: move | Soviet group: move on | 20959 of 27057 |
| Soviet group: move | Soviet group: lose men, tanks or Morale to Finns near them | 175 of 27057 |
| Soviet group: move | Soviet group: their tanks go on alone | 126 of 27057 |
| Soviet group: move | Soviet group: take a Strategic Point | 132 of 27057 |
| Soviet group: move | Soviet group: their anti-tank gun is lost | 20 of 27057 |
| Soviet group: move | Platoon: loses men or Morale when they come close | 1258 of 27057 |
| Soviet group: move | Platoon: is attacked where they are | 4272 of 27057 |
| Soviet group: move | Platoon: its leader falls | 216 of 27057 |
| Soviet group: move | Squad: its leader falls | 188 of 27057 |
| Branch General: the guns fire | Soviet commander: a truck is lost | 9 of 836 |
| Company: an Order has brought it here | Soviet commander: a truck is lost | 22 of 1109 |
| Company: an Order has brought it here | Company: writes what it sees from there | 1087 of 1109 |
| Company: an Order has brought it here | Platoon: its leader tells the squads | 8 of 1109 |
| Branch General: sends an Order to a company | Company: the Order is lost | 1 of 1175 |
| Company: an Order arrives | Company: goes no further, because it is thrown back | 216 of 1109 |
| Company: goes back | Company: goes no further, because it is thrown back | 160 of 344 |
| Platoon: a fight ends | Company: goes no further, because it is thrown back | 713 of 8322 |
| Company: goes back | Platoon: takes a Strategic Point there | 2 of 344 |
| Platoon: goes back to its post | Platoon: takes a Strategic Point there | 7 of 1938 |
| Platoon: goes back to its post | Platoon: attacks | 2 of 1938 |
| Platoon: goes back to its post | Soviet commander: a truck is lost | 2 of 1938 |
| Platoon: runs | Platoon: takes a Strategic Point that is empty | 1 of 711 |
| Platoon: gets supplies | Platoon: its leader asks for more | 4 of 15 |
| Platoon: attacks | Platoon: men run | 117 of 645 |
| Platoon: is attacked | Platoon: surrenders when it is surrounded | 44 of 7938 |
| Platoon: loses men | Platoon: surrenders when it is surrounded | 184 of 15822 |
| Platoon: loses men | Platoon: goes back | 19 of 15822 |
| Platoon: loses Morale | Platoon: goes back | 20 of 49159 |
| Platoon: is attacked | Platoon: goes back | 8 of 7938 |
| Platoon: sends a squad to help another | Squad: gives men for it | 1 of 1 |
| Soviet group: lose men or Morale | Soviet group: surrender when they are surrounded | 26 of 34905 |
| Soviet group: move | Platoon: attacks them where they are | 147 of 27057 |
| Soviet group: get supplies | Soviet group: have enough again | 1 of 13295 |
| Soviet group: tanks go on alone | Soviet group: they take a Strategic Point | 1 of 127 |
| Soviet group: tanks go on alone | Soviet group: their anti-tank gun is lost | 1 of 127 |
| Branch General: the War begins | Platoon: a radio breaks by itself | 9 of 28 |
| Platoon: a fight ends | Platoon: its leader tells the squads | 1 of 8322 |
| Soviet group: move | Platoon: its anti-tank gun is lost | 40 of 27057 |
| Platoon: a fight ends | Soviet commander: a truck is lost to those who fought | 1 of 8322 |
| Soviet group: tanks go on alone | Soviet group: they move | 119 of 127 |
| Soviet group: tanks go on alone | Soviet group: they shell someone | 118 of 127 |
| Soviet group: tanks go on alone | Platoon: loses men or Morale to them | 17 of 127 |
| Soviet group: tanks go on alone | Company: writes that it sees them | 77 of 127 |
