# Models and sounds

Every model and every sound of the game is made by a script in this repo. What covers the models are photographs from [Poly Haven](https://polyhaven.com/license), which the scripts download. All of it is [CC0](https://creativecommons.org/publicdomain/zero/1.0/) (public domain).

The scripts need Python with `bpy`, `numpy`, `scipy`, `pillow` and `soundfile`. Run one again after changing it, for example with `python art/models.py`, and commit what it writes. Nobody has to open Blender.

## Models

| Files in `game/models` | What it is | Source | License |
| --- | --- | --- | --- |
| `finn.men`, `finn_far.men` | Finnish soldier, close by and far away | `art/men.py` | CC0 |
| `leader.men`, `leader_far.men` | The Platoon Leader | `art/men.py` | CC0 |
| `runner.men`, `runner_far.men` | Runner | `art/men.py` | CC0 |
| `soviet.men`, `soviet_far.men` | Soviet soldier | `art/men.py` | CC0 |
| `spruce.glb`, `spruce_mid.glb`, `spruce_far.glb` | Spruce | `art/trees.py` | CC0 |
| `pine.glb`, `pine_mid.glb`, `pine_far.glb` | Pine | `art/trees.py` | CC0 |
| `t26_hull.glb`, `t26_hull_wreck.glb`, `t26_turret.glb`, `t26_turret_wreck.glb` | T-26 tank, and its wreck | `art/models.py` | CC0 |
| `t28_hull.glb`, `t28_hull_wreck.glb`, `t28_turret.glb`, `t28_turret_wreck.glb` | T-28 tank, and its wreck | `art/models.py` | CC0 |
| `truck_white.glb` | Finnish truck | `art/models.py` | CC0 |
| `truck_green.glb` | Soviet truck | `art/models.py` | CC0 |
| `sled_finnish.glb`, `sled_soviet.glb` | Horse sled with its driver | `art/models.py` | CC0 |
| `bomber_finnish.glb`, `bomber_soviet.glb` | Bomber with two engines | `art/models.py` | CC0 |
| `fighter_finnish.glb` | Finnish fighter, and the aircraft for reconnaissance | `art/models.py` | CC0 |
| `bomb.glb` | Bomb | `art/models.py` | CC0 |
| `tank_gun.glb` | Anti-tank gun | `art/models.py` | CC0 |
| `bunker.glb` | Bunker | `art/models.py` | CC0 |
| `ruin.glb` | Destroyed bunker | `art/models.py` | CC0 |
| `foxhole.glb` | Foxhole for one man | `art/models.py` | CC0 |
| `house.glb` | House | `art/models.py` | CC0 |
| `crater.glb` | Shell crater | `art/models.py` | CC0 |
| `blood.glb` | Blood on the snow | `art/models.py` | CC0 |
| `m27.glb` | M/27 rifle | `art/held.py` | CC0 |
| `hand_left_*.glb`, `hand_right_*.glb`, `hand_works_*.glb`, `sleeve.glb` | The player's hands, bare and in mittens, and their sleeve | `art/held.py` | CC0 |
| `mosin.glb` | Mosin-Nagant rifle | `art/models.py` | CC0 |
| `svt38.glb` | SVT-38 rifle | `art/models.py` | CC0 |
| `suomi.glb` | Suomi submachine gun | `art/models.py` | CC0 |
| `lahti_saloranta.glb` | Lahti-Saloranta light machine gun | `art/models.py` | CC0 |
| `degtyarev.glb` | Degtyarev light machine gun | `art/models.py` | CC0 |
| `rifle_bolt.glb` | Bolt of the two bolt action rifles | `art/held.py` | CC0 |
| `rifle_clip.glb` | Clip of five rounds | `art/models.py` | CC0 |

The ground of the Summa battle, the trench, the barbed wire, the sky, the falling snow and the smoke have no files. The game builds them while it runs.

The ground of the Karelian Isthmus is made from maps and measurements of others: [its sources](isthmus.md#sources).

## Photographs

| Files in `game/textures` | What it is | Source | License |
| --- | --- | --- | --- |
| `surfaces_color.jpg`, `surfaces_shape.webp` | Cloth, steel, wood, stone, snow, earth and bark | `art/textures.py`, from [poly_wool_herringbone](https://polyhaven.com/a/poly_wool_herringbone), [green_metal_rust](https://polyhaven.com/a/green_metal_rust), [rust_coarse_01](https://polyhaven.com/a/rust_coarse_01), [rough_wood](https://polyhaven.com/a/rough_wood), [weathered_planks](https://polyhaven.com/a/weathered_planks), [rough_concrete](https://polyhaven.com/a/rough_concrete), [red_brick](https://polyhaven.com/a/red_brick), [snow_02](https://polyhaven.com/a/snow_02), [snow_floor](https://polyhaven.com/a/snow_floor), [brown_mud_03](https://polyhaven.com/a/brown_mud_03), [snow_03](https://polyhaven.com/a/snow_03), [pine_bark](https://polyhaven.com/a/pine_bark), [bark_brown_02](https://polyhaven.com/a/bark_brown_02) | CC0 |
| `spruce.webp`, `spruce_snow.webp`, `spruce_far.webp`, `spruce_far_snow.webp` | Branches of a spruce, and a whole one | `art/trees.py`, from [fir_tree_01](https://polyhaven.com/a/fir_tree_01) | CC0 |
| `pine.webp`, `pine_snow.webp`, `pine_far.webp`, `pine_far_snow.webp` | Branches of a pine, and a whole one | `art/trees.py`, from [pine_tree_01](https://polyhaven.com/a/pine_tree_01) | CC0 |

## Sounds

| Files in `game/sounds` | What it is | Source | License |
| --- | --- | --- | --- |
| `rifle_0.ogg`, `rifle_1.ogg`, `rifle_2.ogg`, `rifle_far_0.ogg`, `rifle_far_1.ogg`, `rifle_far_2.ogg` | Rifle shot | `art/sounds.py` | CC0 |
| `round_0.ogg`, `round_1.ogg`, `round_2.ogg` | One round of the player's automatic weapon | `art/sounds.py` | CC0 |
| `burst_0.ogg`, `burst_1.ogg`, `burst_2.ogg`, `burst_far_0.ogg`, `burst_far_1.ogg`, `burst_far_2.ogg` | Machine gun burst | `art/sounds.py` | CC0 |
| `cannon_0.ogg`, `cannon_1.ogg`, `cannon_2.ogg`, `cannon_far_0.ogg`, `cannon_far_1.ogg`, `cannon_far_2.ogg` | Tank gun and anti-tank gun | `art/sounds.py` | CC0 |
| `explosion_0.ogg`, `explosion_1.ogg`, `explosion_2.ogg`, `explosion_far_0.ogg`, `explosion_far_1.ogg`, `explosion_far_2.ogg` | Artillery shell | `art/sounds.py` | CC0 |
| `grenade_0.ogg`, `grenade_1.ogg`, `grenade_2.ogg` | Grenade, charge and small shell | `art/sounds.py` | CC0 |
| `whiz_0.ogg`, `whiz_1.ogg`, `whiz_2.ogg` | Bullet that flies past | `art/sounds.py` | CC0 |
| `ringing.ogg` | Ears that ring after a shell | `art/sounds.py` | CC0 |
| `step_0.ogg`, `step_1.ogg`, `step_2.ogg`, `step_3.ogg`, `step_4.ogg` | Step in the snow | `art/sounds.py` | CC0 |
| `bolt.ogg` | Rifle bolt | `art/sounds.py` | CC0 |
| `clip.ogg` | Loading a clip | `art/sounds.py` | CC0 |
| `one_round.ogg` | Loading one round | `art/sounds.py` | CC0 |
| `magazine.ogg` | Changing a magazine | `art/sounds.py` | CC0 |
| `telephone.ogg` | Field telephone | `art/sounds.py` | CC0 |
| `wind.ogg` | Wind | `art/sounds.py` | CC0 |
| `front.ogg` | Guns on the rest of the front | `art/sounds.py` | CC0 |
| `tank.ogg` | Tank engine and tracks | `art/sounds.py` | CC0 |
| `truck.ogg` | Truck engine | `art/sounds.py` | CC0 |
| `plane.ogg` | Aircraft engines | `art/sounds.py` | CC0 |
