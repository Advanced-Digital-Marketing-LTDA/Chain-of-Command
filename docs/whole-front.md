# The whole front

Andrew's decisions of 28 December 2026 for phase 2, after the pilot. This is a plan, and nothing here is built. [The full Winter War](winter-war-plan.md) puts it into steps. [The command levels](command-levels.md) says when each level comes. Terms are in the [glossary](../CONTEXT.md).

## The map

- It covers the whole Karelian Isthmus first, then the rest of the border. It is made from real terrain data.
- The player can walk anywhere. The ground loads around them, as far out as the game can go while it holds 60 frames per second. That distance has to be measured.

## The Soldier

- The player can become any Finnish soldier. Soviets aren't playable in the Winter War.
- They can ignore their Squad Leader and do what they want, but disobeying Orders lowers their Standing.
- If they run away from the enemy against Orders, their own squad shoots at them. So does anyone else who is close enough to see it, and nobody else.

## The generals

- **Corps General:** gives divisions their areas and objectives, and moves reserves.
- **Army General:** splits the front between corps, and picks where the main effort goes.
- **Supreme Commander:** splits men, Supply and aircraft between armies, and decides on big retreats. They mark [objectives](supreme-commander.md) for the corps. In later, larger Wars they manage several fronts.
- AI generals follow the same rules as company commanders today: they obey, refuse and lie. Their skill and Temperament follow the real person.
- The player can make [anyone automatic or manual](command-levels.md#automation), from the generals above the divisions down to a squad.
- Generals change on the dates when they really did. [Step 6](winter-war-plan.md#6-the-war-on-the-isthmus) says who follows one who dies earlier.
- Any general up to the Supreme Commander can be removed. The successor in the same Post starts from zero. Nobody can remove the Supreme Commander until the Leader is in the game.

## The course of the War

- It starts as it really did, with the men and equipment each side had. New divisions and supplies arrive when they really did.
- Everything else is up to the commanders. The Soviets want to take Helsinki. In the real war their 7th Army was to take [Viipuri first, then Helsinki](https://en.wikipedia.org/wiki/Winter_War).
- Lost men and equipment trickle back, but only as many a day as each side really got. After 13 March 1940 they go on at the rate of the last weeks. A country can only run out of them once [the Leader](command-levels.md#when-each-level-comes) is in the game.
- There are no peace talks until then either. The Soviets win by taking Helsinki. Finland wins if no Soviets are left on its territory on 13 March 1940, the day the real war ended. If some are, the War goes on, and Finland wins on the day the last of them is driven out. Andrew decided this on 30 December 2026.

## Balance

- Over the whole front and the whole War, the Soviets win most of the time and the Finns lose most of the time. The pilot is the opposite, because [the Finns won the first battle of Summa](situation-map.md).
- As in the pilot, the numbers of men and equipment stay historical. Skill, tactics and the other modifiers set the balance.

## Aircraft

[The air](air.md) has the rules as they are built.

- The number of flights is the historical one. Finland flew [about 5,900 combat sorties, and the Soviets 83,000 to 100,000](https://www.oocities.org/finnmilpge/fmp_faf_statistics39_40.html), 63% of them over the Isthmus. Over the 105 days of the war, that is about 57 a day against 800 to 950.
- Weather, daylight and the general's Standing decide which Air Missions are accepted. Every refusal gives a reason.
- From above and in first person, the player sees aircraft fly by and drop bombs.
- An aircraft that flies over a unit spots it, friend or enemy. The [Situation Map](situation-map.md#commanding) then shows where it is, like for a unit that other Finns see.

## Anti-aircraft guns

- They stand still at strong points: along trenches, at supply depots, in towns and at Headquarters.
- Each shot has a small chance to hit, so a gun doesn't bring an aircraft down just because it is there. Finnish 20 mm guns needed [about 474 shots for each aircraft](https://www.jaegerplatoon.net/AA_GUNS1.htm), and 40 mm guns [392](https://www.jaegerplatoon.net/AA_GUNS2.htm).
- Finland could mobilize [only 11 heavy and 7 light batteries](https://www.doria.fi/bitstream/handle/10024/119972/FDS%2010%20OCR.pdf?sequence=2) at the start, split about evenly between the front and the home area.
- No source found so far puts any at Summa in December 1939.

## Weather

This is built. [Weather and daylight](weather.md) has the rules and the sources.

- It changes from day to day and from place to place: temperature, clouds, wind, snowfall and fog. The stored random seed decides it, within what that month was really like.
- The winter was very cold. The Isthmus reached [-43 °C on 16 January 1940](https://en.wikipedia.org/wiki/Winter_War).
- **Snow on the ground** slows trucks and men. Skis help.
- **Snowfall and fog** shorten sight and [ground aircraft](air.md).
- **Deep cold** causes frostbite in men without winter equipment.
- **Ice** on lakes and the sea gets thicker with the cold. It carries men first, and tanks later.
- **Daylight** follows the date and how far north a place is.

## Numbers to find

The exact numbers of men, guns, anti-tank guns, anti-aircraft guns, tanks and aircraft of both sides, for every part of the front, with their sources and the dates when more arrived. They are in [real-forces.md](real-forces.md).
