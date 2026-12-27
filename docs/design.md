# Game design

Capitalized terms are defined in the [glossary](../CONTEXT.md).

## The game

- **War:** the Winter War, with a historical start and an open outcome. It can begin months early, so the Leader has time to prepare, and it can run longer than it really did.
- **Posts:** Leader, Supreme Commander, Branch General, Platoon Leader, Squad Leader and Soldier. The player keeps one Post per War. Free switching comes later.
- **Orders:** the player can obey, improvise or refuse, and is judged by what they do. The result changes their Standing with their superior, and AI subordinates treat the player the same way.
- **Staff:** the layers between Branch General and Platoon Leader are an unseen system that turns large Orders into small ones. The player can see where each Order came from.
- **Information:** upper Posts see a Situation Map built from Reports that can be late, wrong, lies or lost. [Orders and Reports](orders-and-reports.md) has the full rules.
- **Time:** one continuous clock with pause and fast-forward. It slows down by itself when something needs the player.
- **Death or Removal:** the player continues in the same Post, but skills, Standing and Trust reset. Removal of the Leader ends the War.
- **Saves:** the player can save at any time. Death is permanent by default, and free reloading is an option at the start.
- **Success:** the country's result and the results of the player's own Post both count. For Finland, better terms than history is a win.
- **Real people:** the top Posts use real names. Everyone from Branch General down is fictional.
- **Look and controls:** isometric low-poly 3D with strong snow, light and sound. The lower Posts control their own character directly.
- **Length:** 8-12 hours for a full War in the lower Posts, 4-6 in the upper ones.
- **Technology:** Godot 4.8, a separate Rust simulation, GDScript for screens and input, and traditional game AI, on Windows and Linux.

## The pilot

- **Battle:** Summa, December 1939, playing as Finland. About 30-40 Finns face 100-150 Soviets and a few tanks.
- **Playable Posts:** Platoon Leader and army Branch General.
- **Branch General controls:** positions, reserves, artillery, hold or withdraw, Air Missions and Supply.
- **Done when:** Andrew, who is playtesting and debugging it, says it works.

The [pilot plan](pilot-plan.md) breaks this into steps.

## Later, in order

1. The other four Posts, with the Leader's full economy last
2. The Soviet side, a playable air force and named AI officers
3. Co-op, then versus
4. New Theaters and the navy
