# First person, closer to a real shooter

On 1 January 2027 Andrew asked for first person to look and play as much like a real first-person shooter as possible, such as Arma 3 and Arma Reforger. It may cost no money, little time and little processing power. On 2 January 2027 Andrew moved it up, and answered [24 questions](first-person-answers.md) about it. His answers win where this page differs. Step 1 is built.

[First person](first-person.md) has the rules of today. They stay unless this page changes them.

## The answer

Most of the feel comes from how the weapon and the body move, not from how finely they are drawn. Movement is arithmetic for one man, so it costs almost no processing power and needs no models. It comes first.

The detail belongs in the player's own hands and weapon. They fill more of the screen than anything else, and there is only ever one pair of them.

## What others do

Arma Reforger is the newest example, and its players go further still. Their mods show what they miss:

- **[Hands On](https://reforger.armaplatform.com/workshop/F26C9CD1DDF4D30E-HandsOn)** (December 2026, 44,000 downloads): the weapon lags behind fast turns and settles when you stop. Crouching, lying down and resting it on something steady it. Aiming tires the arms, breath can be held for a moment, and bullets close by blur the edge of the view.
- **[Overhauled Recoil System](https://reforger.armaplatform.com/workshop/7D52524320261021)** (November 2026): recoil follows from the weight and speed of the bullet and the weight of the weapon. The player has to pull the muzzle back down.
- **[GRASS](https://reforger.armaplatform.com/workshop/695CCD6862FED446)** (August 2026): a simulated body holds the weapon, and the shoulder takes the kick.
- **Reforger itself** keeps [heavy breathing](https://reforger.armaplatform.com/news/changelog-august-13-2026) after running, and lets mods steer the direction of the recoil.

These are ideas to learn from. Their code isn't used.

## Where this game stands

| A real shooter | This game today | Step |
| --- | --- | --- |
| The bullet goes where the barrel points | It goes astray at random around the sights, by up to 0.8 m at 100 m. The sights drift by about a third of that. | 1 |
| The weapon has weight and lags behind a turn | It is fixed to the middle of the view | 1 |
| No crosshair | A crosshair, unless the player aims | 1 |
| The muzzle stays up after a shot | It comes back by itself in 0.3 seconds | 1 |
| Breath and a rest steady the aim | Only crouching does | 1 |
| Near misses are felt | They [blur and shake the view](under-fire.md), for the AI too. Built. | 2 |
| Walls and woods change the sound | Only distance does | 2 |
| Walking, running and sprinting | [Three paces, with a moment to start and stop](moving.md). Built. | 3 |
| Lying down, leaning, climbing | [All of them, and jumping](moving.md). Built, but for fences and windows. | 3 |
| Hands on the weapon | Hands in mittens hold it, work the bolt and push in the clip. Above 5 °C they are bare. Built. | 4 |
| A detailed weapon | The M/27 has 13,000 triangles, with photographs of wood and steel. The other five have about 1,000. | 4 |
| Men who flinch and stumble | 25 poses, most of them for walking and running | 5 |

## Steps

Each step ends with a build. The order is the most feel for the least work first. Work and processing cost are estimates until step 1 of the [graphics plan](graphics.md#1-measure) can measure them.

| Step | Work | Processor | Graphics card | New models |
| --- | --- | --- | --- | --- |
| 1. The rifle has weight | Small | Almost none | None | None |
| 2. Being shot at | Small to medium | Some, for sound | A little | None |
| 3. The body | Medium | Almost none | None | None |
| 4. Hands and weapons | Large | Almost none | A little | Hands, 6 weapons |
| 5. The men around | Large | None | A little | New poses |

### 1. The rifle has weight

Built. [First person](first-person.md#what-is-built) has its rules.

- **Sway replaces luck:** the bullet leaves where the barrel points, with only the small spread of a real rifle. The random part of today becomes movement that the player sees and can time. Skill, nerves, wounds and breath decide how large it is, so a poor shot still misses more.
- **Lag:** the muzzle trails a fast turn, moves a little before the view follows, and settles.
- **No crosshair:** from the hip, the player looks along the barrel.
- **Recoil** is worked out from the bullet and the weapon, with the numbers of [bullet drop](first-person.md#bullet-drop). The player brings the muzzle back down.
- **Steadier:** holding the breath for a few seconds, crouching, and resting the weapon on a trench edge, a trunk or a window. Running makes it worse until the player has caught their breath.
- **Quick answer:** the time from moving the mouse or pressing a key to seeing it is measured. The war moves in 20 steps a second and the view is drawn between the last two, so the player's own steps show up to a twentieth of a second late. The player's own eyes get ahead of that.

The AI shoots as it does today.

**Done when:** a miss always has a cause that the player could see, and Andrew likes shooting.

### 2. Being shot at

- **Bullets close by** blur the edge of the view for a moment, harder for shaken nerves. They throw up snow and splinters, as today.
- **Shells close by** shake the view, throw snow and earth over it, and leave the ears ringing.
- **Sound** is muffled by houses, hills and trench walls, and echoes in woods and bunkers. [Nexus Resonance](https://store.godotengine.org/asset/movec/nexus-resonance/) brings Steam Audio to Godot for this. Only the nearest sounds get it.
- **Breathing and heartbeat** tell the player about breath and nerves without a number.

Blur and shaking can be turned down in the settings.

**Done when:** the player ducks without being told to.

### 3. The body

- **Three paces:** walking, running and sprinting. Speeding up, stopping and turning around take a moment, and deep snow makes them slower.
- **Lying down,** which hides and steadies as it does for the AI.
- **Leaning** to both sides, around a trunk or the corner of a trench.
- **Climbing** out of a trench, over a fence and through a window.
- **The same for everyone:** being seen and being hit follow where the body really is, for the player and for the AI.

**Done when:** the player can fight from behind every kind of cover in the game.

### 4. Hands and weapons

- **Hands** in mittens or gloves hold the weapon, work the bolt and push in the clip. Godot 4.8 can [bend an arm towards a grip](https://docs.godotengine.org/en/4.8/classes/class_twoboneik3d.html) by itself. So each weapon needs the places of its grips and its moving parts, not a full set of animations.
- **Weapons** get about 20,000 triangles and textures for wood and steel, only in the player's hands. Everyone else's stay as they are.
- **No tricks needed for walls:** Godot's [materials](https://docs.godotengine.org/en/4.8/classes/class_basematerial3d.html) can draw the weapon with its own field of view and keep it out of walls.
- **Legs and sleeves** are seen when the player looks down.

The M/27 comes first and Andrew looks at it before the other five are made.

**Done when:** all six weapons are loaded and fired by hands that touch them.

### 5. The men around

- **More poses:** flinching, stumbling, falling in different ways, loading, throwing and climbing.
- **Same way of drawing:** the graphics card keeps posing everyone from a table, so hundreds of men cost about as much as now. More poses take more memory, not more time.
- **Look:** at the level of Easy Red 2, which Andrew chose for [men](graphics.md#the-target).

**Done when:** the player can tell from what a man does whether he is hit, afraid, loading or aiming.

## Free tools

| For | Tool | License | What it gives |
| --- | --- | --- | --- |
| Models, hands and poses | [Blender](https://pypi.org/project/bpy/), run by the [scripts in this repo](assets.md) | GPL for the tool, not for what it makes | Everything, as today |
| Bodies and hands to start from | [MPFB](https://extensions.blender.org/add-ons/mpfb/), for Blender | [CC0](https://static.makehumancommunity.org/about/license.html) for its core models. Each added one is checked by itself. | A human body with bones |
| Walking, climbing, falling | [Universal Animation Library 2](https://quaternius.itch.io/universal-animation-library-2) | CC0 | 42 free animations. Its page lists none with a rifle. |
| Fitting animations to a body | [Mesh2Motion](https://cgworld.jp/flashnews/01-202608-Mesh2Motion.html) | MIT for the tool. Its animations have different licenses, so each is checked. | 162 animations for people |
| Sound behind walls | [Nexus Resonance](https://store.godotengine.org/asset/movec/nexus-resonance/) | MIT | Muffling, echo and direction |
| Textures | [Poly Haven](https://polyhaven.com/license) | CC0 | Wood, cloth, steel and snow |

Poses with a rifle, bolt and clip come from scripts, because these libraries list none. Nothing with a license that limits selling the game goes into it.

## Limits

- **Speed:** each step may add at most 1 millisecond to a frame on the [modest computer](graphics.md#the-target), and the game stays at 60 frames a second.
- **Money:** nothing is bought and nothing is subscribed to.
- **Tests:** each mechanic is tested by itself with rules that always hold. For example, a better shot never sways more than a poorer one under the same conditions.

## Left out

- **Changing to Arma's or War Thunder's engine:** the feel comes from the steps above, which Godot can do. The game would have to be rebuilt.
- **Full physics for the body that holds the weapon,** as in GRASS: springs for lag and recoil give most of the feel with much less work.
- **Near photo-real men:** Andrew chose simpler ones, because there are hundreds of them.
