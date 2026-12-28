# Game design

Capitalized terms are defined in the [glossary](../CONTEXT.md).

## The game

- **War:** the Winter War, with a historical start and an open outcome. It can begin months early, so the Leader has time to prepare, and it can run longer than it really did.
- **Posts:** Leader, Supreme Commander, Branch General, Platoon Leader, Squad Leader and Soldier. The player can [change Post at any time](command-levels.md#changing-level) in the same War, which step 11 of the [pilot plan](pilot-plan.md) builds.
- **Orders:** the player can obey, improvise or refuse, and is judged by what they do. The result changes their Standing with their superior, and AI subordinates treat the player the same way.
- **Staff:** the layers between Branch General and Platoon Leader are an unseen system that turns large Orders into small ones. The player can see where each Order came from.
- **Information:** upper Posts see a Situation Map built from Reports that can be late, wrong, lies or lost. [Orders and Reports](orders-and-reports.md) has the full rules.
- **Time:** one continuous clock with pause and fast-forward. It slows down by itself when something needs the player.
- **Death or Removal:** the player continues in the same Post, but skills, Standing and Trust reset. Removal of the Leader ends the War.
- **Saves:** the player can save at any time. Death is permanent by default, and free reloading is an option at the start.
- **Success:** the country's result and the results of the player's own Post both count. For Finland, better terms than history is a win.
- **Real people:** all major figures are real people, from the Leader down to the generals. Everyone from Platoon Leader down is fictional.
- **Look and controls:** isometric low-poly 3D with strong snow, light and sound. The lower Posts control their own character directly.
- **Length:** 8-12 hours for a full War in the lower Posts, 4-6 in the upper ones.
- **Technology:** Godot 4.8, a separate Rust simulation, GDScript for screens and input, and traditional game AI, on Windows and Linux.

## The pilot

- **Battle:** Summa, from 17 December 1939 until one side wins, playing as Finland. In person, about 30-40 Finns face 100-150 Soviets and a few tanks. The Branch General commands a regiment of nine companies on a map of the real ground.
- **Playable Posts:** Platoon Leader, army Branch General and Supreme Commander, with switching between them at any time.
- **Platoon Leader's map:** the platoon can move and fight anywhere in the Sector, and a small map shows where it is.
- **Branch General controls:** defend, attack, withdraw, Patrols, artillery, Air Missions and Supply. [The Situation Map and the Sector](situation-map.md) has the rules.
- **Done when:** Andrew, who is playtesting and debugging it, says it works.

The [pilot plan](pilot-plan.md) breaks this into steps.

## Later, in order

1. Aerial reconnaissance, and squad leaders with their own responsibility
2. The other Posts, with the Leader's full economy last. [The command levels](command-levels.md) has the plan for how each one plays, with eight Posts instead of six
3. The Soviet side, a playable air force and named AI officers
4. Co-op, then versus
5. New Theaters and the navy
