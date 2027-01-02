# The guns

Where the artillery of both sides stands, and how far it fires from there. The code is in `crates/simulation/src/gun_positions.rs`. The coastal forts are in [The long war](long-war.md#coastal-forts).

## Rules

- **Positions:** each line that a division can hold has its own gun positions, spread evenly along it. When the front moves to another line, the guns go to the positions there.
- **Range:** nobody fires at a place that is out of reach of every position. Such an Order costs no shells. Observers who move the shells onto the enemy can't move them out of reach either. Guns that lose their reach after the Order, because the enemy or the line has moved, don't fire or stop firing. Those shells are lost.
- **Overrun:** a position is silent while an enemy is within 1 km of it.
- **The covering group** has one battalion of its own behind the line that it holds, until it is back at the main line.
- **The Soviet guns** stand on the other side of each line by the same rules. They come up only once some of their infantry is ahead of them. An attack beyond their range comes without a barrage, and they don't shell the player's platoon there. A barrage stops when they lose their reach.
- **At Summa,** the Soviet guns are a Strategic Point. If the Finns take it, they are silent.

| | Positions of a division | Away from the line | Range |
| --- | --- | --- | --- |
| Finns | 3, or one for every 400 shells a day where no more than 800 come | 3.5 km | 10.6 km |
| Soviets | 3 | 4.5 km | 13.5 km |
| Long Soviet guns, which fire at [railways](logistics.md) | the same | 4.5 km | 17.2 km |

## On the general's map

Each Finnish position has the sign of artillery. While the player picks a place for the guns or for a fort, circles show how far they reach. A click outside them says that it is too far.

## Sources

- **Finnish battalions:** a division's artillery regiment had three battalions, most with [eight 76 K/02 and four 122 mm howitzers](https://www.oocities.org/finnmilpge/fmp_kt_units39_40.html). The groups ahead of the main line had separate battalions, says the same list.
- **Finnish range:** the 76 K/02 fired [7.9 km, and 10.6 km with its trail dug in](https://www.jaegerplatoon.net/ARTILLERY3.htm), which was usual.
- **Soviet range:** the 76 mm model 1902/30 with the long barrel fired [13.5 km](https://www.jaegerplatoon.net/ARTILLERY3.htm), and the 152 mm ML-20 [17.2 km](https://en.wikipedia.org/wiki/152_mm_howitzer-gun_M1937_(ML-20)).
- **Forts:** 254 mm guns fired [about 27.5 km](https://www.jaegerplatoon.net/COASTAL_ARTILLERY3.htm) and 152 mm Canet guns [about 20 km](https://www.jaegerplatoon.net/COASTAL_ARTILLERY2.htm).

## Chosen by Claude

Andrew hasn't confirmed these yet: that guns stand a third of their range from the line, 1 km for an overrun position, one range for all guns of a side although the howitzers reached less, and that the guns are at their new positions as soon as the front has moved.
