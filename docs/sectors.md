# Sectors side by side

A War on the whole Isthmus holds many Sectors next to each other. That they can go on at once is step 1 of [the full Winter War](winter-war-plan.md), and the War on the Isthmus is step 6. Terms are in the [glossary](../CONTEXT.md).

## The start

The War starts on 30 November 1939 with every Finnish division on the Isthmus, each with its real general, regiments and part of the main line, and with whoever came at it. The numbers of men and tanks and the names are those of [the real forces](real-forces.md). A general is a named, real person on both sides. Platoon Leaders and everyone below them are made up.

| Division | General | Covering group | Soviets against it |
| --- | --- | --- | --- |
| 4th | Oscar Nordenswan | Group Uusikirkko, 12 companies | 5,628 men, 35 tanks |
| 5th | Selim Isakson | Group Muolaa, 15 companies | 11,070 men, 361 tanks |
| 1st | Taavetti Laatikainen | None, it is a reserve | Nobody yet |
| 11th | Eino Koskimies | Group Lipola, 9 companies | 15,567 men, 105 tanks |
| 8th | Claës Winell | Group Rautu, 9 companies | 7,002 men, 469 tanks |
| 10th | Viljo Kauppila | Group Metsäpirtti, 3 companies | 11,315 men, 70 tanks |

- **The player** picks a division, a Post, and whether to begin in the main line or in the covering group.
- **Any other character:** they can go over to any Finnish character in any division at any time. They are there within a minute of the War. If this one can't be played any more by then, they are someone with the same Post in the strongest platoon that has one. The division they leave goes on under its AI general, and whoever they were there waits for them.
- **At most 6,000 Soviets** come at a division at a time. The others wait behind them.

## Covering groups

They stand between the border and the main line and delay the Soviets. The Division General commands them like any other company.

- **Lines:** each company makes a stand at one line after the other, up to five of them.
- **Going back:** a company goes to its next line once it sees twice as many enemies as it has men, or once the Soviets hold a place behind it. A tank counts as ten men. No date makes it go.
- **How far aside that place can be:** 10 km, and as much more as it is behind the company.
- **Mines:** they have mined the roads. Soviets who march on a place before the main line that the Finns still hold go at 35% of their pace.
- **Orders:** a company goes from line to line until the general sends it anywhere else. From then on it only does what it is ordered to. One Order can go to the whole group. An AI general leaves them to delay.
- **At the end** a company goes behind the main line and belongs to the division from then on.

## On the march

- **By a click on the big map** a Platoon Leader takes the platoon along, a Squad Leader the squad, and a soldier goes alone. The march stops for a fight, or once the player takes a step by hand.
- **Water** has to [bear whoever goes over it](isthmus.md#ice).
- **Tanks** go on roads and over open ground, not through woods. On the way to the main line they stay with their infantry. For each of them, the chance to break down is 0.3% on each kilometre. A Soviet tank is repaired and comes again with a new group. A Finnish one is lost.

## A Sector is data

The roads and trenches, the Strategic Points, the starting places, the units and the direction of the enemy are in files. Those of the Isthmus are in [isthmus.json](../crates/simulation/sectors/isthmus.json). They all lie on [the same ground](isthmus.md). Summa's own is [summa.json](../crates/simulation/sectors/summa.json), where tests check that every Post works.

## Where Sectors meet

They meet once in every minute of the War:

- **Seeing:** each learns who is within 2 km of its own people. Finns see and report Soviets there, and Soviets see Finns. Those men count when it is decided who holds a place, who is cut off, and whether shells would hit their own side.
- **Moving:** Soviets who attack go over to another Sector if its Finns are the nearest ones within 1 km, and at least 200 m nearer than any other. A group takes its men, tanks, Morale and Supply along. Nobody goes to or from a Sector that is won.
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

The covering groups were back at the main line after four days. The real ones were [by 6 December](https://en.wikipedia.org/wiki/Winter_War).
