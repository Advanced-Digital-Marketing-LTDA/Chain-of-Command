# Pilot plan

The pilot answers one question: is it fun when an Order comes down, someone acts on it, and a Report goes back up? The steps reach a rough version of that loop by step 4, before most of the art and content.

Capitalized terms are defined in the [glossary](../CONTEXT.md).

## The battle

The first Soviet attack on Summa ran from [16 to 22 December 1939](https://en.wikipedia.org/wiki/Battle_of_Summa), and Finland held. Three facts from it shape the pilot:

- **Tanks and infantry came apart.** On 19 December the Finns let tanks roll past their trenches, then stopped the infantry behind them. The player can win the same way.
- **The Finns lacked effective anti-tank weapons.** Tanks are dealt with up close or left behind the line.
- **Finnish aircraft were too few to support ground troops.** Finland had [114 combat aircraft fit for duty](https://en.wikipedia.org/wiki/Aerial_warfare_in_the_Winter_War) at the outbreak. So the pilot leaves the air force out, and it comes [after the pilot](command-levels.md#air-and-weather).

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

Put 40 Finns, 150 Soviets and 5 tanks on a snowy, wooded piece of ground, all moving. Trees and other repeated scenery use [MultiMesh split into chunks](https://forum.godotengine.org/t/multimesh-vs-renderingserver-meshinstances-for-an-extremely-high-number-of-instances/143319), so the engine can skip what is off screen.

**Done when:** it holds 60 frames per second on Andrew's machine.

### 4. The loop, in rough form

The player moves, shoots and directs squads as Platoon Leader, using plain shapes for art. One Order arrives, such as "hold until dark". The player obeys, improvises or refuses, and a Report goes up. A bare Division General screen shows that Report arriving late or wrong.

**Done when:** Andrew has played both sides of the loop and says whether it is worth building further. **This is the first point to stop or change the design.**

### 5. The full loop

Andrew played both sides of step 4 and called the loop a core part of the game. Build the rest of [Orders and Reports](orders-and-reports.md): telephone, radio and Runners, Confirmations, a reason in every Order, demanded Reports, lies, Temperaments and the Roll Call.

**Done when:** a cut Link changes how a battle goes, and the Roll Call exposes a lie the player told.

### 6. The platoon battle

Add trenches, bunkers, barbed wire, cover, artillery fire, tanks, close-range anti-tank attacks, and AI for both sides.

- **Cover:** a trench protects better than trees, and a bunker better still. Each of the two bunkers has a machine gun that fires bursts and sweeps whoever stands close together, and tank cannons destroy bunkers that have fired.
- **Squads** have one automatic weapon each, a light machine gun or a [Suomi submachine gun in its place](https://en.wikipedia.org/wiki/Suomi_KP/-31), which fires bursts at enemies within 50 m.
- **Barbed wire** stops infantry until there is a gap. Six men cut two gaps in about 20 seconds, while the others lie down and shoot at the trench. Shells tear the wire, and tanks flatten it. The platoon closes the gaps at midnight.
- **The assault:** once through the wire, attackers run for the trench and fight there hand to hand, where men in the trench have the better place and win three times out of five. Before that they shoot at the trench even if they see nobody in it, but hit half as often.
- **Artillery** shells the line before every attack.
- **Tanks** come with each of the three attacks: one, then two, then two. While the platoon shoots, they wait for their infantry. If it keeps down, they drive past the line and are soon on their own.
- **Tanks fire** a cannon and the machine gun beside it. Most are the [T-26](https://en.wikipedia.org/wiki/T-26) with a 45 mm gun. Three in ten are the [T-28](https://en.wikipedia.org/wiki/T-28_(medium_tank)) with a 76 mm gun and two more machine guns in small turrets on the hull, which only reach ahead.
- **A lone tank** sees little. Men can get close and destroy it with a Charge. Rifles and machine guns can't harm it.
- **The AI** fights both sides. Without the player, squads keep down when tanks come ahead of the infantry, and go after lone tanks.

**Done when:** the platoon can win or lose the battle, and separating tanks from infantry works as a tactic.

### 7. Standing, Trust, Fear and Removal

Failed disobedience lowers Standing and successful improvisation can raise it. Low Standing brings worse support, then Removal. Squads with low Trust hesitate or disobey. Fear, Execution and lies by AI Platoon Leaders follow [Orders and Reports](orders-and-reports.md#fear-and-punishment).

- **From day to day,** Standing, Trust and Fear carry over. Step 9 has the rules for how the battle itself goes on.
- **Standing, Trust and Fear** go from 0 to 100. Standing and Trust start at 50, and Fear at 0.
- **Standing** changes at the end of the day with what the platoon did, its lies and the demands it ignored. For the Division General it depends on whether the line held. Below 35 they lose reserves. Nobody removes them in the pilot.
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

### 9. The Division General

The player commands a regiment of nine companies with six platoons each on a real map of the ground around Summa and Lähde. One of the 54 platoons is the one the Platoon Leader Post plays. The map shows only what has been reported, about the Finns and about the enemy. [The Situation Map and the Sector](situation-map.md) has the full rules.

It is built in three parts. Each ends with a build to play, and the next one starts only when Andrew says so.

1. **The real map:** the ground, moving companies, Orders, the guns and Sightings of the enemy. A first version with four fixed parts of the front and blocks for companies is replaced.
   **Done when:** a battle can be played from the map, and a wrong Report can cause a wrong decision.
2. **Whole days:** 24-hour days that follow on from each other, Strategic Points, night, [Morale](morale.md), and shells and men that arrive at midnight. Both Posts play the same battle, which ends only when one side wins.
   **Done when:** a battle can be won or lost after several days, and holding more roads and supply points brings more shells and men.
3. **The Soviet commander:** it reacts to what its own men report. Patrols, surrender, [Skills](skill-and-experience.md), and company commanders with their own Standing, Trust and Fear are built here too.
   **Done when:** the Soviets attack in different places depending on what the player does, and a Patrol can find an attack before it comes.

### 10. The Platoon Leader on the wider map

**Built on 28 December 2026**, together with Andrew's notes from playing it: historical troop numbers, Orders to whole regiments, battalions, companies or platoons, one unbroken trench, a free camera, shells you can see, attacks that cut the wire and storm the trench, and exact positions for platoons in trenches, towns and at supply points. [The Situation Map and the Sector](situation-map.md) has the rules.

On 28 December 2026 Andrew said the Platoon Leader plays in "one confined little area that isn't very fun". The platoon gets the whole map of the Sector to move on, in the same battle as everyone else.

- **Where you are:** a small map in the corner shows the platoon's place in the Sector and the piece of ground on the screen.
- **Moving:** the platoon can leave its line, maneuver, and take or attack Strategic Points anywhere in the Sector. Leaving a place without an Order counts as disobedience, as in [Orders and Reports](orders-and-reports.md).
- **Orders to move:** the Division General can send the platoon to another place, to take it, hold it or give it up.
- **The ground** around the platoon comes from the Sector's map: its woods, roads, villages, trenches and hills. The rest of the battle stays in [simplified form](adr/0002-full-detail-only-near-the-player.md).

**Done when:** the platoon can leave its trench, cross the map and take a Strategic Point, both on its own decision and by Order, and Andrew always knows where on the map it is.

### 11. Changing command and first person

**Built on 28 and 29 December 2026.** [First person](first-person.md#what-is-built) has the details.

The player can switch between the Division General, the Platoon Leader and the Squad Leader at any time in the same battle. [Changing level](command-levels.md#changing-level) has the rules. The Supreme Commander comes after the pilot.

- **The battle carries on:** the clock, positions, losses and Orders stay as they are. The AI takes over the Post the player leaves.
- **Any platoon or squad:** the player can take over any of them in the Sector. One character at each level is always their own.
- **Squad Leader:** a first-person shooter. The player fights with the squad, commands it and takes Orders from the Platoon Leader. [First person](first-person.md) has the rules for weapons, wounds, commands and shouting.
- **Runners** can be seen running between Headquarters, platoons and squads.
- **Every man is real** within about 1 km of the player, on both sides.
- **Squad tactics by skill:** a poor squad leader has his men bunch up and all move at once. A very good one lets half of them fire while the others move, and picks where the machine gun stands. [Skill and experience](skill-and-experience.md#squad-leaders) has the numbers.
- **Squad leaders answer for their squad.** They have their own Standing and share [the blame](morale.md#who-is-blamed) when its men run.
- **Anti-tank guns:** the Finns get two for each regiment, because they had [only two Bofors guns per regiment](https://media.wfyi.org/fireandice/history/molotov_cocktail_pt2.htm) in early December 1939. A few stood [near Lähde](https://en.wikipedia.org/wiki/123rd_Rifle_Division) in February 1940. Charges stay the main weapon against tanks. [The Situation Map and the Sector](situation-map.md) has the numbers. On 18 December, [artillery knocked out 10 tanks and men at close range 15](https://en.wikipedia.org/wiki/123rd_Rifle_Division).
- **Nobody removes the Division General** in the pilot.
- **Platoon Leader:** can switch between the view from above and first person.
- **Binoculars** for Platoon Leaders and Squad Leaders.
- **Time** can be sped up in first person too, and goes back to normal speed when something important happens.

**Done when:** the player can go from each of the three Posts to the others and back in one battle, fight it in first person, and nothing in it is lost or restarted.

### 12. Supply

**Built on 29 December 2026.** [Logistics](logistics.md#what-the-pilot-uses) has the numbers.

Ammunition, food, fuel and winter equipment travel by truck from depots on the roads of the map, and can be attacked and cut off. Most of it is calculated in the background and reported, as [Logistics](logistics.md) describes. The Division General gives each regiment, battalion or company high, normal or low priority, and the trucks run by themselves. This replaces the shells and men that simply arrive at midnight in step 9. Air Missions come [after the pilot](command-levels.md#air-and-weather).

**Done when:** a unit that loses Supply fights worse, whichever Post the player holds.

### 13. Death and Replacements

**Built on 29 December 2026.** [Skill and experience](skill-and-experience.md#starting-from-zero) has the numbers.

A player whose character is killed, removed or executed is at once in the nearest living character at the same level, with no Skills, experience, Standing or Trust. Skills such as aim and stamina grow during the War. Permanent death is the default, and free reloading is a choice at the start.

**Done when:** losing a veteran hurts, and the next character can still win.

### 14. Look and sound

**Built on 29 December 2026.** [Models and sounds](assets.md) lists every asset, and [First person](first-person.md#look-and-sound) says how it looks and sounds.

CC0 low-poly models replace the plain shapes, with snow, light and sound. The same models serve the view from above and first person. There is no tutorial, because Andrew is the only player for now.

**Done when:** every asset is listed with its source and CC0 license, and step 3's frame rate still holds.

### 15. Playtest

Andrew plays the Division General, the Platoon Leader and the Squad Leader from start to finish, and switches between them. Bugs and balance problems are fixed as they are found.

**Done when:** Andrew says it works.

## Later: tactics by skill on the ground

**Built** for generals, platoons, [squads](skill-and-experience.md#squad-leaders) and [soldiers](skill-and-experience.md#tactics-of-a-soldier). [The Situation Map and the Sector](situation-map.md) lists the tactics of the first two.

The AI knows a list of tactics for its level, good and poor, and its skill and experience decide which of them it can choose and how well it does them.

- **Squad:** a poor leader has his men bunch up and all move at once. A very good one lets half of them fire while the others move, and picks where the machine gun stands.
- **Soldier:** a poor one fires too early and stays in the open. A very good one waits for a sure shot, changes his place after firing and goes for a tank from its blind side.

Both sides use the same list.

## Later: better graphics and battle effects

**Being built** since 2 January 2027, as [Andrew's answers](look.md) say. Andrew chose this on 29 December 2026. It was to come after [phase 4](command-levels.md#when-each-level-comes), once all eight command levels work from top to bottom, and builds on [step 14](#14-look-and-sound).

On 31 December 2026 Andrew added that everything should look better, not only soldiers and battles, without slowing the game down and without needing lots of paid tools.

- **Everything:** ground, snow, trees, buildings, trenches, vehicles, weapons, sky and light all get better models, textures and lighting.
- **Land, light, vehicles and smoke:** at the level of [War Thunder](https://store.steampowered.com/app/236390/War_Thunder/), which Andrew chose on 31 December 2026.
- **Men:** models, textures and animations at the level of [Easy Red 2](https://store.steampowered.com/app/1324780/), so that hundreds of them can be drawn at once.
- **Battle effects:** explosions, smoke, muzzle flashes, tracers, and nights lit by flares.
- **Speed:** the game stays at 60 frames per second or more all the time. Lights and smoke in big barrages are limited to keep it there. Fine detail is drawn only close to the player, with the [tools the engine already has](https://docs.godotengine.org/en/stable/tutorials/performance/optimizing_3d_performance.html) for simpler models far away and for skipping what is hidden.
- **Cost:** free tools do the work. Models keep coming from [scripts in this repo](assets.md), and textures and models can also come from free CC0 libraries such as [Poly Haven](https://polyhaven.com/license). Nothing is bought unless Andrew says yes to it first.

The first part is a test scene on Andrew's machine: a night barrage with as many soldiers as the largest battle. It shows how many lights and how much smoke the game can draw, and how long the rest of the work takes.

[Graphics that run on modest computers](graphics.md) has the steps, and what War Thunder does to look good on them.

**Done when:** the largest battle, at night and under a barrage, never drops below 60 frames per second on Andrew's machine, and Andrew likes how it looks.

## Later: a more detailed map

**Being built** since 2 January 2027, as [Andrew's answers](look.md) say. Andrew asked for this on 31 December 2026: today the map is mostly small houses dotted around a trench. It comes together with the [better graphics](#later-better-graphics-and-battle-effects), after phase 4, and has the same limits on speed and cost.

[The ground of the Isthmus](isthmus.md) already has the real heights, woods, water, roads, railways and places of houses. This fills them in:

- **Villages and farms:** several kinds of houses, with barns, sheds, saunas, wells, fences, woodpiles and yards. Churches, schools, shops and stations stand where the old maps show them.
- **Roads and railways:** ditches, bridges, culverts, telephone poles, signposts, snowbanks and wheel tracks.
- **Woods and fields:** trees of different ages, undergrowth, stumps, fallen trunks, boulders, field edges and frozen streams.
- **Defenses:** trenches with corners, firing steps, dugouts, stores and paths to the rear, along with wire, tank obstacles and gun positions.
- **Traces of the war:** craters, burned houses, broken trees, wrecks, ski tracks and trodden snow, which stay where they were made.

What a man can hide behind, walk into or be stopped by follows the same rules for the player and the AI. The Situation Map shows bridges, villages and defenses too, as far as a commander would know of them.

**Done when:** a village, a farm, a wood and a stretch of the line each look different from the next one, the player can tell where they are without the map, and the game stays at 60 frames per second on Andrew's machine.

## Later: a command wheel for the squad

**Plan only.** Andrew asked for this on 31 December 2026: a wheel that pops up, as in many shooters, in place of a long list of keys for the squad. It comes after [phase 4](command-levels.md#when-each-level-comes).

The player holds one key and the wheel opens. It first shows categories, and picking one shows the options inside it. The [commands of today](first-person.md#commanding-the-squad) fit into these:

| Category | Options |
| --- | --- |
| Move | Go there, follow me |
| Attack | Attack there, go after the nearest tank |
| Fire | Open fire, hold fire, keep down |
| Squads, as the Platoon Leader | One squad, the reserve, every squad |
| Squad Leader, as the Platoon Leader | Praise, blame |

- **Place:** an Order that needs a place goes to where the player looked or pointed when the wheel opened.
- **Both views:** the wheel works the same in first person and from above, for the Squad Leader and the Platoon Leader.
- **Same rules:** an Order from the wheel is [shouted or carried by a Runner](first-person.md#orders-to-a-squad), like any other.
- **Keys:** the wheel replaces the separate keys for squad commands. Moving, shooting and everything else the player does alone keep theirs.
- **New commands** go into a category, not onto a new key.

**Done when:** the player can give every squad command from the wheel, without knowing any other key for it.

## Left out of the pilot

The other five Posts, Air Missions, weather, the economy, named AI officers, a playable air force, aerial reconnaissance and the rest of the front.

## Time and cost

Before step 10 and the Squad Leader were added, the pilot was estimated at 90-110 hours of Andrew's time. That is 5-6 weeks at 20 hours a week, or about $200 on a $100/month Claude plan.
