# A game that runs fast and stays cool

On 2 January 2027 Andrew said that the game ran fast but heated the computer up, and that it got hotter the longer it ran. They answered 24 questions about what they want instead. This page keeps the questions, the answers and what was built.

## The questions and answers

| | Question | Andrew's answer |
| --- | --- | --- |
| 1 | Most frames per second in first person? | 60 |
| 2 | On the maps? | 60 |
| 3 | While paused? | The same as while playing |
| 4 | When another window is in front? | The war pauses |
| 5 | How many cores? | At least six whenever there is enough work, idle otherwise |
| 6 | The fastest speed? | Slower and cooler |
| 7 | When is it hottest? | After the game has run for a while. It keeps getting hotter |
| 8 | What gets hot? | The processor |
| 9 | A "cool and quiet" switch? | No, the game is always efficient |
| 10 | Which computer should reach 60? | Andrew's own: an RTX 4060 or 4070, and 8 GB of memory |
| 11 | In the largest battles? | Never below 60 |
| 12 | Resolution? | 1440p |
| 13 | Steam Deck? | It has to work on Bazzite, which Andrew uses |
| 14 | Loading? | Up to 30 seconds, then no stutters |
| 15 | Graphics settings? | None. All of it is automatic |
| 16 | At the first start? | A short test picks how finely the game is drawn |
| 17 | If the frame rate drops later? | The game never changes anything by itself |
| 18 | Draw fewer pixels and sharpen them (FSR)? | Always |
| 19 | What gets simpler first? | Shadows |
| 20 | Distant trees as flat pictures? | From 300 m |
| 21 | Do distant soldiers move less smoothly? | No, they always move normally |
| 22 | The size of battles? | The real number of men on every computer |
| 23 | Craters, wrecks and the dead? | Craters and wrecks stay for good. The dead go after a few days |
| 24 | The frame rate on screen? | Always |

## What is built

- **60 frames a second** is the most, everywhere.
- **The maps, the desks and the light** are brought up to date 20 times a second, and at once when the player does something or something happens. Men, tanks and the player's eyes move in every frame.
- **Another window in front** pauses the war and draws 10 frames a second. The war goes on once the game is in front again, unless the player had paused it.
- **The fastest speed** is 480×, which was 960×. A quiet day takes three minutes.
- **Cores:** the other Sectors of the front are shared out over every core but one. The player's own Sector and the drawing have that one.
- **The test at the first start** draws the trenches of Summa at 1440p or more, from the finest of four levels down, until the graphics card needs 9 ms or less for a frame. The game keeps the level in `graphics.cfg`, and tests again only when another graphics card is in the computer.

| Level | Shadows | Pixels drawn in each direction | Smoothed edges |
| --- | --- | --- | --- |
| 1 | 4096, in 4 layers | 77% | 4× |
| 2 | 2048, in 2 layers | 77% | 4× |
| 3 | 2048, in 2 layers | 67% | 2× |
| 4 | 1024, in 1 layer | 50% | 2× |

- **The same on every level:** men, smoke, cover and how far anyone sees.
- **Trees** have all their branches up to 300 m in first person.
- **Loading:** the ground around the player is complete before the war begins.
- **Craters** stay for good, also when the player leads another platoon. A shell that lands around the middle of an old crater replaces it.
- **The dead** lie where they fell for three nights. Up to 2,000 of them are kept, and those who fell first go first. Wrecks stay.

## What was measured

Measured on 2 January 2027 on a cloud computer with four cores and no graphics card, after an hour of war on the Isthmus. 100% is one core that never rests.

| | Before | After |
| --- | --- | --- |
| A soldier at 1× | 38% at 144 frames a second | 10% at 60 |
| The Branch General at 1× | 70% at 144 frames a second | 10% at 60 |
| The Branch General at the fastest speed | 130% at 37 frames a second, 956× | 43% at 59, 479× |

- **Where the heat came from:** the whole map and every desk were drawn again in each frame, although hardly anything on them had changed. The war itself takes about 0.02 ms of a frame at 1×.
- **What grew with time:** all the dead of a day were worked out again about 12 times a frame, wherever they lay. Now only those close to the player are.
- **The largest battle in Summa,** with 371 Finns and 580 Soviets close by: showing it takes 1.4 ms of the 16.7 ms that a frame has, and 3.5 ms at most.
- **Still to be measured** on Andrew's computer: the graphics card, and the temperature over an evening.
