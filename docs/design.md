# Game design

Capitalized terms are defined in the [glossary](../CONTEXT.md).

## The game

- **War:** the Winter War, with a historical start and an open outcome. It can run longer than it really did.
- **Posts:** Leader, Supreme Commander, Army General, Corps General, Division General, Platoon Leader, Squad Leader and Soldier. The player can [change Post at any time](command-levels.md#changing-level) in the same War.
- **Orders:** the player can obey, improvise or refuse, and is judged by what they do. The result changes their Standing with their superior, and AI subordinates treat the player the same way.
- **Staff:** the layers between Division General and Platoon Leader are an unseen system that turns large Orders into small ones. The player can see where each Order came from.
- **Information:** upper Posts see a Situation Map built from Reports that can be late, wrong, lies or lost. [Orders and Reports](orders-and-reports.md) has the full rules.
- **Time:** one continuous clock with pause and fast-forward. It slows down by itself when something needs the player.
- **Death, Removal or Execution:** the player is at once in the nearest living character at the same level, whose Skills, experience, Standing and Trust start at zero. A Leader who loses all support is [replaced](leader.md#losing-power), and the War goes on.
- **Saves:** the player can save at any time. Death is permanent by default, and free reloading is an option at the start.
- **Success:** the country's result and the results of the player's own Post both count. For Finland, better terms than history is a win.
- **Real people:** all major figures are real people, from the Leader down to the generals. Everyone from Platoon Leader down is fictional.
- **Look and controls:** low-poly 3D with strong snow, light and sound. The Platoon Leader plays from above or in first person. The Squad Leader and the Soldier play in [first person](first-person.md).
- **Length:** 8-12 hours for a full War in the lower Posts, 4-6 in the upper ones.
- **Technology:** Godot 4.8, a separate Rust simulation, GDScript for screens and input, and traditional game AI, on Windows and Linux.

## The pilot

- **Battle:** Summa, from 17 December 1939 until one side wins, playing as Finland. In person, about 30-40 Finns face 100-150 Soviets and a few tanks. The Division General commands a regiment of nine companies on a map of the real ground.
- **Playable Posts:** Division General, Platoon Leader and Squad Leader, with switching between them at any time.
- **Platoon Leader's map:** the platoon can move and fight anywhere in the Sector, and a small map shows where it is.
- **Division General controls:** defend, attack, withdraw, Patrols, artillery and Supply. [The Situation Map and the Sector](situation-map.md) has the rules.
- **Done when:** Andrew, who is playtesting and debugging it, says it works.

The [pilot plan](pilot-plan.md) breaks this into steps.

## Later, in order

1. **Phase 2:** the Soldier, then the Corps General, the Army General and the Supreme Commander, with the whole front, the air force, weather and daylight
2. **Phase 3:** commanders of regiments, battalions and companies who are simulated one by one
3. **Phase 4:** [stealth, special missions, raids, motti in any weather, extreme cold, air command and their consequences](new-ways-to-fight.md), then phase 4.5 with better first person, graphics and maps
4. **Phase 5:** the Leader with the full economy and peace talks, then phase 5.5 with [a start in any month of the war](start-dates.md)
5. **Phase 6:** [war on the sea](war-on-the-sea.md)
6. **Phase 7:** Operation Barbarossa, Germany's invasion of the Soviet Union in 1941, with several fronts and a deeper economy
7. **Phase 8:** all of Europe
8. **Phase 9:** Asia
9. **Phase 10:** the rest of the world

The Soviet side of the Winter War won't be playable. Multiplayer waits until Andrew brings it up again.
