# Sectors side by side

A War on the whole border holds many Sectors next to each other. That they can go on at once is step 1 of [the full Winter War](winter-war-plan.md), and the War on the Isthmus is step 6. Terms are in the [glossary](../CONTEXT.md).

## The start

The War starts on 30 November 1939 with every Finnish division on the whole border, each with its real general, regiments and part of the main line, and with whoever came at it. The numbers of men and tanks and the names are those of [the real forces](real-forces.md). A general is a named, real person on both sides. Platoon Leaders and everyone below them are made up.

| Division | General | Covering group | Soviets against it |
| --- | --- | --- | --- |
| 4th | Oscar Nordenswan | Group Uusikirkko, 12 companies | 5,628 men, 35 tanks |
| 5th | Selim Isakson | Group Muolaa, 15 companies | 11,070 men, 361 tanks |
| 1st | Taavetti Laatikainen | None, it is a reserve | Nobody yet |
| 11th | Eino Koskimies | Group Lipola, 9 companies | 15,567 men, 105 tanks |
| 8th | Claës Winell | Group Rautu, 9 companies | 7,002 men, 469 tanks |
| 10th | Viljo Kauppila | Group Metsäpirtti, 3 companies | 11,315 men, 70 tanks |

These are the ones on the Isthmus. [The whole border](border.md) lists those in the north. [The long war](long-war.md) says who comes later, who takes over from whom, and how new men and supplies come.

- **The player** picks a division, a Post, and whether to begin in the main line or in the covering group.
- **Any other character:** they can go over to any Finnish character in any division at any time. They are there within a minute of the War. If this one can't be played any more by then, they are someone with the same Post in the strongest platoon that has one. The division they leave goes on under its AI general, and whoever they were there waits for them.
- **At most 6,000 Soviets** come at a division at a time. The others wait behind them. Good leaders bring up more at once, and the best up to 13,500.

## Covering groups

They stand between the border and the main line and delay the Soviets. The Division General commands them like any other company.

- **Lines:** each company makes a stand at one line after the other, up to five of them.
- **Going back:** a company goes to its next line once it sees twice as many enemies as it has men, or once the Soviets hold a place behind it. A tank counts as ten men. No date makes it go.
- **How far aside that place can be:** 10 km, and as much more as it is behind the company.
- **Mines:** they have mined the roads. Soviets who march on a place before the main line that the Finns still hold go at 15% of their pace.
- **Orders:** a company goes from line to line until the general sends it anywhere else. From then on it only does what it is ordered to. One Order can go to the whole group. An AI general leaves them to delay, until the division has to go back to another line. Then they go along.
- **Getting away:** a platoon that is caught on its way back breaks off its fight, and nobody on foot catches it again before it gets there. The same goes for every company that withdraws.
- **At the end** a company goes behind the main line and belongs to the division from then on.

## Lines

Every division has the lines that it can hold, from the border to the rear, along [the trenches that are on the ground](isthmus.md#the-lines-behind-the-main-line). Each line has its own posts and Headquarters.

- **Which lines there are:** the lines of the covering group first, then the main line. The 4th, 5th, 1st and 11th Divisions have an intermediate and a rear line behind it. The 8th and 10th stand at the Vuoksi and Suvanto and have none, because III Corps held its line to the end of the real war.
- **Names:** every line is named after a place on it or near it, such as the Kivennapa line. `sectors/isthmus.json` has them. The main lines, from the west to the east, are Kuolemajärvi, Summa, Oinala, Vuoksi and Taipale. These names are the game's own.
- **The Sector moves with its men.** Every ten minutes the Staff looks where the companies are. Once more than half of them are nearest to another line, that one is the division's front: its Headquarters, its telephones and its posts are there from then on. Covering groups don't count.
- **What stays as it is:** everyone's place, the Strategic Points and who holds them, and what each side has lost.
- **The anti-tank guns** come along to the posts of the new line, unless a fight is going on beside them.

## Generals above the divisions

The real Corps Generals, the General of the Army of the Isthmus and the General of the Soviet 7th Army plan every evening at 21:00. Each of them counts the enemy with an error that depends on their skill, up to 30% for an average one.

**The Finns.** The Corps General writes to their divisions, and the General of the Army to a division without a corps. An Order takes as long to arrive as the Staff needs. What counts is how many Soviets there are for each Finn, and for how many evenings in a row they have been behind the line. That is 300 men behind it, or a major Strategic Point in their hands.

| The Order | When |
| --- | --- |
| Go back to the next line | Four evenings behind the line on days when the Soviets attack, and at least 1.2 Soviets for each Finn |
| Go back to the next line | Another division under the same general would be more than one line further back |
| Take back a place | It is lost and not before the line, and there are fewer than 0.6 Soviets for each Finn |
| Go ahead to the next line | Nobody is behind the line, and there are fewer than 0.2 Soviets for each Finn |
| Take a place for a neighbour | The division has almost no enemies, and one within 20 km is too weak to take back what it has lost |
| Hold the line | Anything else |

A division goes one line at a time. The AI Division Generals carry these Orders out with the companies they have. A player can do so or not.

**The Soviets.** The Army General picks one division for the main attack: many Soviets for each Finn, and close to Viipuri. A quarter of the men and tanks who wait behind the other divisions leave for it every night and get there a day later. The main attack doesn't wait for more men. Elsewhere they attack once they are strong enough, stay with fewer men than the Finns have, and go back to what they hold with fewer than 0.6 for each Finn.

Attacks that have cost too many of their men without taking a place are [called off for two to ten days](balance.md#what-was-changed), the main attack too. The better their leaders, the shorter. Every further time that they fail, they prepare twice as long for the next one. Before they are at the main line, they always go on. Whoever is attacking already goes on. How many Soviets go where once nothing is left to take is in [Winning the war](winning.md#after-a-breakthrough).

A Finnish general whom the player has made [manual](command-levels.md#automation) plans nothing. For [the corps that the player commands](corps.md), only the player writes Orders. What the Orders do to a general's Standing is in [Orders and Reports](orders-and-reports.md#orders-to-a-division-general).

## On the march

- **By a click on the big map** a Platoon Leader takes the platoon along, a Squad Leader the squad, and a soldier goes alone. The march stops for a fight, or once the player takes a step by hand.
- **Water** has to [bear whoever goes over it](weather.md#ice).
- **Tanks** go on roads and over open ground, not through woods. On the way to the main line they stay with their infantry. For each of them, the chance to break down is 0.3% on each kilometre. A Soviet tank is repaired and comes again with a new group. A Finnish one is lost.

## A Sector is data

The roads and trenches, the Strategic Points, the starting places, the units and the direction of the enemy are in files. Those of the Isthmus are in [isthmus.json](../crates/simulation/sectors/isthmus.json), and the others in [border.json](../crates/simulation/sectors/border.json). They all lie on [the same ground](isthmus.md). Summa's own is [summa.json](../crates/simulation/sectors/summa.json), where tests check that every Post works.

## Where Sectors meet

They meet once in every minute of the War:

- **Seeing:** each learns who is within 2 km of its own people. Finns see and report Soviets there, and Soviets see Finns. Those men count when it is decided who holds a place, who is cut off, and whether shells would hit their own side.
- **Moving:** Soviets who attack go over to another Sector if its Finns are the nearest ones within 1 km, and at least 200 m nearer than any other. A group takes its men, tanks, Morale and Supply along. If their new commander has nothing left to take, they stay with those Finns until the next plan. Nobody goes to or from a Sector that is won.
- **Around the player:** Soviets within 1,300 m of the player's platoon belong to the player's Sector, so everyone there is real.
- **A lost Strategic Point** anywhere slows the clock, and the player is told which one it was.

What is still to come: guns hit only units of their own Sector, and a Platoon Leader doesn't see the neighbour's units in 3D.

## Several cores

Between two meetings no Sector needs another, so each is calculated on whichever core is free. The player's own is calculated by the core that draws the game, while the others are already on their way to the next meeting. Meetings always happen at the same steps and in the same order. So the same seed gives the same War on any number of cores.

## Measured

`cargo run --release --example isthmus_war 9` runs nine days without the game and shows what each division has lost. On 31 December 2026, on a cloud machine with four cores:

| | Limit | Measured |
| --- | --- | --- |
| The slowest day | 90 s | 61 s, the fourth |
| The other days | 90 s | 11 to 40 s |
| 99 of 100 frames of a general at 960× | 8 ms | 2.8 ms |
| The longest frame of a general at 960× | 8 ms | 5.1 ms |
| A saved game | 50 MB | 3.2 MB |

With nobody at the controls, three days of January and three of the February attack were played in real time at 960× on 1 January 2027, on the same machine, together with the changes of PR 113:

| | Limit | 30 December to 1 January | 18 to 20 February |
| --- | --- | --- | --- |
| A day | 90 s | 91 to 96 s | 96 to 99 s |
| 99 of 100 frames | 16.7 ms | 7.0 to 8.2 ms | 10.3 to 31.5 ms |
| The longest frame | 16.7 ms | 39 ms | 139 ms |

Most of the covering groups were back at the main line between 5 and 7 December. The real ones were [by 6 December](https://en.wikipedia.org/wiki/Winter_War).
