# Sectors side by side

One War can hold many Sectors next to each other. This is step 1 of [the full Winter War](winter-war-plan.md). Terms are in the [glossary](../CONTEXT.md).

## A Sector is data

The ground, the roads and trenches, the Strategic Points, the starting places, the units and the direction of the enemy are in a file. Summa's is [summa.json](../crates/simulation/sectors/summa.json). The rules know nothing about Summa itself.

A Sector lies on a common map by its south-western corner and by how far its north is turned. So Sectors can face different ways and still touch. Each one also knows the ground of its neighbours, 2 km deep.

## What happens at a border

Neighbours meet once in every minute of the War:

- **Seeing:** each learns who is on the ground it knows beyond the border. Finns see and report Soviets there, and Soviets see Finns. Those men count when it is decided who holds a place, who is cut off, and whether shells would hit their own side.
- **Moving:** Finnish platoons can be ordered across the border and stay with their own company. Soviets who attack go over to the neighbour if its Finns are the nearest ones within 1 km, and at least 200 m nearer than any other. With nobody near, they go over once they are 100 m into its ground. A group takes its men, tanks, Morale and Supply along.
- **Fighting:** whoever has gone over fights the Finns there like any other group.
- **Around the player:** Soviets within 1,300 m of the player's platoon belong to the player's Sector, so everyone there is real.
- A Sector that one side has won stands still, and nobody goes over to it or from it.

What is still to come, once Sectors lie on [the ground of the Isthmus](isthmus.md): guns hit only units of their own Sector, the player's own platoon stays in its Sector, and a Platoon Leader doesn't see the neighbour's units in 3D.

## Several cores

Between two meetings no Sector needs another, so each is calculated on whichever core is free. The player's own is calculated by the core that draws the game, while the others are already on their way to the next meeting. Meetings always happen at the same steps and in the same order. So the same seed gives the same War on any number of cores.

## Try it

The box "Fight 61 copies of Summa at once" on the first screen starts such a War. The player has the middle copy. The bottom of the screen and `play-log.txt` show how the others stand, the frame rate and the longest wait for the War in a frame. The usual start plays Summa alone.

To measure it without the game: `cargo run --release --example side_by_side 61 105`.

## Measured

On 29 December 2026, on a cloud machine with four cores, for 61 copies:

| | Limit | Measured |
| --- | --- | --- |
| One day of war while all of them fight | 90 s | 15 s |
| All 105 days | 10 minutes | 3 minutes |
| The longest wait in a frame at 960× | 4 ms | 3.1 to 3.8 ms |
| A saved game | 50 MB | 9 MB |

- One copy alone takes half as long as before: about 0.5 s for a day instead of 1.1 s on that machine.
- Every copy of Summa is won or lost by day 11, and then stands still. If all 61 fought on all 105 days, that would take about 26 minutes.
- A Sector without any Soviets costs about a third of one that fights.
- The Soviets of Summa attack far from the borders, so none went over in a day and a half of five copies. Tests place them at a border to check it.
