# Pilot plan

The pilot answers one question: is it fun when an Order comes down, someone acts on it, and a Report goes back up? The steps reach a rough version of that loop by step 4, before most of the art and content.

Capitalized terms are defined in the [glossary](../CONTEXT.md).

## The battle

The first Soviet attack on Summa ran from [16 to 22 December 1939](https://en.wikipedia.org/wiki/Battle_of_Summa), and Finland held. Three facts from it shape the pilot:

- **Tanks and infantry came apart.** On 19 December the Finns let tanks roll past their trenches, then stopped the infantry behind them. The player can win the same way.
- **The Finns lacked effective anti-tank weapons.** Tanks are dealt with up close or left behind the line.
- **Finnish aircraft were too few to support ground troops.** Finland had [114 combat aircraft fit for duty](https://en.wikipedia.org/wiki/Aerial_warfare_in_the_Winter_War) at the outbreak. Most Air Missions are refused, and an accepted one matters.

The platoon and its strongpoint are fictional. The ground, dates and pressure are Summa's.

## Code layout

| Folder | Contents |
|---|---|
| `crates/simulation` | All rules, in Rust, with no reference to Godot |
| `crates/godot-bridge` | The thin connector between the simulation and Godot, using godot-rust |
| `game` | The Godot project: drawing, sound, menus and input, in GDScript |

Functional and property tests sit beside the simulation, with [proptest](https://crates.io/crates/proptest) for the property tests. Mutation testing with [cargo-mutants](https://crates.io/crates/cargo-mutants) shows which rules the tests fail to protect.

## Steps

Each step is one pull request, and each ends with something Andrew can check.

### 1. Empty game that runs

Set up the Rust library, the connector, the Godot project, the tests, and automatic Windows and Linux builds. The snowy field's trees are placed by the Rust library, which proves the connection works.

**Done when:** a build opens on Andrew's Bazzite machine and shows a snowy, wooded field, and the Windows build is produced.

### 2. Clock and saves

Build the simulation core: fixed time steps, a stored random seed, pause, fast-forward, and save and load.

**Done when:** the same seed and inputs always give the same result, including after a save and load partway through.

### 3. Drawing test

Put 40 Finns, 150 Soviets and 5 tanks on a snowy, wooded Battlefield, all moving. Trees and other repeated scenery use [MultiMesh split into chunks](https://forum.godotengine.org/t/multimesh-vs-renderingserver-meshinstances-for-an-extremely-high-number-of-instances/143319), so the engine can skip what is off screen.

**Done when:** it holds 60 frames per second on Andrew's machine.

### 4. The loop, in rough form

The player moves, shoots and directs squads as Platoon Leader, using plain shapes for art. One Order arrives, such as "hold until dark". The player obeys, improvises or refuses, and a Report goes up. A bare Branch General screen shows that Report arriving late or wrong.

**Done when:** Andrew has played both sides of the loop and says whether it is worth building further. **This is the first point to stop or change the design.**

### 5. The full loop

Andrew played both sides of step 4 and called the loop a core part of the game. Build the rest of [Orders and Reports](orders-and-reports.md): telephone, radio and Runners, Confirmations, a reason in every Order, demanded Reports, lies, Temperaments and the Roll Call.

**Done when:** a cut Link changes how a battle goes, and the Roll Call exposes a lie the player told.

### 6. The platoon battle

Add trenches, bunkers, barbed wire, cover, artillery fire, tanks, close-range anti-tank attacks, and AI for both sides.

- **Cover:** a trench protects better than trees, and a bunker better still. Each of the two bunkers has a machine gun, and tank cannons destroy bunkers that have fired.
- **Barbed wire** slows infantry down. Tanks flatten it, and infantry nearby uses the gap.
- **Artillery** shells the line before every attack.
- **Tanks** come with each of the three attacks: one, then two, then two. While the platoon shoots, they wait for their infantry. If it keeps down, they drive past the line and are soon on their own.
- **A lone tank** sees little. Men can get close and destroy it with a Charge. Rifles and machine guns can't harm it.
- **The AI** fights both sides. Without the player, squads keep down when tanks come ahead of the infantry, and go after lone tanks.

**Done when:** the platoon can win or lose the battle, and separating tanks from infantry works as a tactic.

### 7. Standing, Trust, Fear and Removal

Failed disobedience lowers Standing and successful improvisation can raise it. Low Standing brings worse support, then Removal. Squads with low Trust hesitate or disobey. Fear, Execution and lies by AI Platoon Leaders follow [Orders and Reports](orders-and-reports.md#fear-and-punishment).

- **Six days:** the War goes on from 17 to 22 December. Every day starts with a full platoon, and Standing, Trust and Fear carry over.
- **Standing, Trust and Fear** go from 0 to 100. Standing and Trust start at 50, and Fear at 0.
- **Standing** changes at the end of the day with what the platoon did, its lies and the demands it ignored. For the Branch General it depends on whether the line held. Below 35 they lose reserves, and below 25 they may be removed.
- **Trust** changes with the losses. Below 40, squads hesitate. Below 30, they refuse some commands. Below 45, an AI Platoon Leader refuses some Orders.
- **Fear** above 20 makes AI Platoon Leaders lie. From 50 on, none of them refuses.

**Done when:** two playthroughs with opposite choices lead to visibly different support and behavior.

### 8. Battles away from the player

Build the simplified math for whole units and the test that compares it with full detail.

- **What it covers:** infantry, tanks, bunkers, artillery, the reserve, and withdrawing by Order or because the Platoon Leader gives up.
- **How it works:** it follows how many men stand, how far the attack has come and what cover there is, five seconds at a time, instead of every man. It starts from the aim, cover, pace and numbers of full detail, and adjusts them with factors tuned to give the same results.
- **The test** plays 400 battles in full detail and compares them with the simplified ones. When the rules of combat change, the numbers at the top of `unit_battle.rs` have to be tuned until it passes again.
- Step 9 uses it for every platoon in the Sector.

**Done when:** over many seeds, both methods pick the same winner within 5 percentage points, and average losses are within 10%.

### 9. The Branch General

This step is being redesigned around a real battlefield map. The decisions so far are in [situation-map.md](situation-map.md), and they replace what is written here where the two differ.

The player commands a sector of six units, one of which contains the platoon, from the Situation Map. They position units, send reserves, assign artillery, and order units to hold or withdraw. The Staff turns those Orders into platoon Orders.

- **The Sector** has four Stretches: the lakeshore, the tree line, the road and the ridge. Each has its own distance to Headquarters, and the ridge has no telephone wires. The platoon is at the tree line.
- **Six Units** of 120 men start every day at full strength. Four hold the line and two are in reserve. A Unit that arrives at a Stretch relieves the one that is there, which goes into reserve.
- **Attacks:** every Stretch is attacked three times. Each attack hits one to three of its platoons, and most of the day's heaviest ones fall on the same Stretch. After an attack, the men who are left spread out over the three platoons again.
- **A Gap** opens where the Soviets break through. A Unit that takes over the Stretch closes it. Two Gaps at once lose the Sector, and so does one that is open for two hours or at dark.
- **The guns** fire for one Stretch at a time, and hit about a quarter of the men in each attack there.
- **The Situation Map** shows every Unit where the Reports put it. The truth comes out in the Roll Call at the end of the day.
- **Out of favour:** below 35 Standing, the Branch General loses one of the two Units in reserve.
- **Balance:** over 240 days, the Sector held on 17% of them without any Orders, and on 85% when the reserve and the guns went wherever a Report asked for help.

**Done when:** a full battle can be played from the map, and a wrong Report can cause a wrong decision.

### 10. Air Missions and Supply

The Branch General requests strikes and interceptions, and the AI air force accepts or refuses. Ammunition, food, fuel and winter equipment travel by road to each unit and can be cut off.

**Done when:** a unit that loses Supply fights worse in both Posts, and every refused Air Mission gives a reason.

### 11. Death and Replacements

A killed Platoon Leader is followed by a Replacement with skills, Standing and Trust reset. Permanent death is the default, and free reloading is a choice at the start.

**Done when:** losing a veteran hurts, and a Replacement can still win.

### 12. Look and sound

Replace the plain shapes with CC0 low-poly models, and add snow, light, weather, sound and a short tutorial for each Post.

**Done when:** every asset is listed with its source and CC0 license, and step 3's frame rate still holds.

### 13. Playtest

Andrew plays both Posts from start to finish. Bugs and balance problems are fixed as they are found.

**Done when:** Andrew says it works.

## Left out of the pilot

The other four Posts, the Soviet side, the economy, named AI officers, a playable air force, multiplayer and the rest of the front.

## Time and cost

The pilot is estimated at 90-110 hours of Andrew's time. That is 5-6 weeks at 20 hours a week, or about $200 on a $100/month Claude plan.
