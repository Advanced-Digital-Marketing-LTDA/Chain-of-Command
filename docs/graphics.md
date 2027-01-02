# Graphics that run on modest computers

On 2 January 2027 Andrew moved this up to now, and [said how it should look](look.md). On 31 December 2026 Andrew asked how War Thunder looks so good on computers that aren't, and how this game can do the same. This page has the answer and the steps. It says how to build the [better graphics and battle effects](pilot-plan.md#later-better-graphics-and-battle-effects) and the [more detailed map](pilot-plan.md#later-a-more-detailed-map), which no longer wait for [phase 4](command-levels.md#when-each-level-comes).

It comes together with the speed of the game: [A game that runs fast and stays cool](performance.md) has Andrew's answers and what is built of steps 1 to 3. Where the two pages differ, that one counts.

## How War Thunder does it

No single trick does it. War Thunder draws little at a time, reuses work, and leaves its expensive effects to strong computers. Its engine, Dagor, is Gaijin's own, and its documentation is public.

- **Low demands at the bottom:** the [minimum](https://store.steampowered.com/app/236390/War_Thunder/) is a GTX 660 and a dual-core processor at 720p. The recommended card is a GTX 1060.
- **Expensive effects are extra:** glints on water exist [only on High and Ultra](https://warthunder.com/en/news/10317-development-eagles-shadow-new-rendering-part-1-en), and the newest lighting [needs an RTX card](https://warthunder.com/en/news/10336-development-eagles-shadow-new-rendering-part-3-en). The best screenshots and the slowest computers don't show the same picture.
- **Small battles, many of them:** [125,430 people](https://icon-era.com/statistics/war-thunder-player-count) have played at once on Steam, but one battle has [at most 32](https://topdesktopgames.com/reviews/war-thunder/). A computer only ever draws one battle.
- **Less detail with distance:** a model has several versions. Dagor's [example](https://gaijinentertainment.github.io/DagorEngine/assets/about-assets/about_assets.html) changes at 70, 200, 550 and 4,000 m, and its tool can [halve the triangles](https://gaijinentertainment.github.io/DagorEngine/dagor-tools/addons/3ds-max/dagor-maxscript-toolbox/lods_and_collisions_generator.html) each time.
- **Distant trees are pictures:** Dagor photographs each tree [from nine sides](https://gaijinentertainment.github.io/DagorEngine/dagor-tools/impostor-baker/impostor_baker.html) in advance and shows the picture that fits.
- **What is hidden isn't drawn:** buildings hold a simple [invisible box](https://gaijinentertainment.github.io/DagorEngine/assets/about-assets/occluder/occluder_box.html), and everything fully behind it is skipped.
- **Work is done once and kept:** dirt on tanks is worked out [when the map loads](https://warthunder.com/en/news/10317-development-eagles-shadow-new-rendering-part-1-en). Shadows of houses and rocks are stored, and [only the parts the sun has changed](https://warthunder.com/en/news/10336-development-eagles-shadow-new-rendering-part-3-en) are redone, with a limit for each frame.
- **Good light is cheap:** a new brightness curve for the whole picture [costs no performance](https://warthunder.com/en/news/10327-development-eagles-shadow-new-rendering-part-2-en), and more truthful reflections on metal and snow cost almost none.
- **The game picks the settings:** Dagor has a [short test](https://gaijinentertainment.github.io/DagorEngine/api-references/quirrel-modules/quirrel-modules/daNetGameLibs/gpuBenchmark.html) that finds the settings for 60 frames per second, and a [panel](https://gaijinentertainment.github.io/DagorEngine/dagor-tools/performance-rate-stat-panel/performance_rate_stat_panel.html) that shows whether the processor or the graphics card is the limit.

## Where this game stands

| War Thunder | This game today | What to do |
| --- | --- | --- |
| Settings for weak and strong computers | Four levels, and a test that picks one | Keep |
| Several versions of each model | Two for men (change at 70 m) and trees (at 300 m in first person). Godot also makes simpler trees, houses and vehicles by itself. | A third for men and trees |
| Pictures of distant trees | None. Every tree is a model, up to about 500 m at Summa and 660 m on the Isthmus. | Make them with a script |
| Skips what is hidden | Only what is outside the view | Try it in villages and behind hills |
| Many copies drawn at once | Yes, for men, trees, tanks and trucks | Keep |
| Stored shadows | Shadows are redrawn, up to 130 m in first person | Fewer and simpler shadows |
| Detailed textures, loaded as needed | Almost no textures: models have painted corners | Add textures, and load them by distance |
| Draws at a lower resolution and sharpens | Yes, with FSR | Keep |

**What is harder here:** War Thunder shows a few dozen vehicles. This game shows hundreds of men on foot, along with the smoke of whole barrages, while it also calculates the war. So men, smoke and the processor need the most care.

**What is easier here:** it is one player on one computer, winter has little grass, and the haze and the dark nights hide what is far away from a man on the ground.

## Airplanes

Andrew added on 31 December 2026 that the game will have airplanes too. [Phase 2](whole-front.md#aircraft) has them fly over and bomb, and a [playable air force](command-levels.md#air-force-and-navy) comes later. They need different things from the graphics:

- **Seen from the ground,** they cost little: there are few of them, and they get simpler with distance like everything else. They stay visible as far away as a man could really see them.
- **Seen from the cockpit,** the whole land lies open. No house or hill hides what is behind it, and the haze is much further off. So distant woods, villages and ground have to be cheap by themselves, which is what the pictures of trees and the joined villages of step 2 are for.
- **The furthest woods** aren't single trees any more, but a dark, rough surface on the ground, as they already are on the Isthmus beyond about 660 m.
- **Trees below the airplane stay:** War Thunder now measures the distance to trees [along the ground](https://warthunder.com/en/news/10336-development-eagles-shadow-new-rendering-part-3-en), because they used to vanish under high airplanes. This game does the same.
- **Speed over the ground:** land has to load faster than an airplane flies, and coarse land comes first, so that there is never a hole.
- **Shadows** close by are fine ones. Those of distant woods and villages are painted into the ground, because War Thunder's way of drawing them [starts at its High setting](https://warthunder.com/en/news/10336-development-eagles-shadow-new-rendering-part-3-en).
- **Men and small things** aren't drawn from high up, where nobody could see them. That leaves room for the land.

## The target

- **Look:** land, light, vehicles and smoke at the level of War Thunder, men at the level of [Easy Red 2](https://store.steampowered.com/app/1324780/). Andrew chose this on 31 December 2026.
- **Modest computer:** 60 frames per second at 1920 × 1080 on Low with a GTX 1060, the card War Thunder recommends.
- **Andrew's computer:** 60 frames per second or more on High. In December 2026 it ran at 132 to 145, but with an RTX 4070 it can't show how a modest one does. The modest target has to be measured on a modest card.
- **Every setting has the same rules:** settings change how something looks, never whether an enemy, smoke or cover is there.

## Steps

Each step ends with a build and starts only when Andrew says so. Speed comes before beauty, because the room it makes decides how much detail fits.

### 1. Measure

- Four scenes, each played the same way every time: a night barrage with as many men as the largest battle, a village, a deep wood, and a fast flight over woods and villages on a clear day, first low and then high.
- A panel shows how long the processor and the graphics card take for each frame, and what takes longest.

**Done when:** the slowest part of each scene is known on both computers.

### 2. Draw less

- **Trees:** a script photographs each kind of tree from several sides and from above, for airplanes. The pictures replace distant models, and cast no shadows.
- **Men:** a third, very simple version for those far away.
- **Hidden things:** houses, bunkers and hills [hide what is behind them](https://docs.godotengine.org/en/stable/tutorials/3d/occlusion_culling.html). Godot warns that this costs more than it saves where little is hidden, so it stays only in scenes where step 1 shows a gain.
- **Villages:** a distant group of houses becomes [one model](https://docs.godotengine.org/en/stable/tutorials/3d/visibility_ranges.html).
- **Shadows:** [less distance and fewer layers](https://docs.godotengine.org/en/stable/tutorials/3d/lights_and_shadows.html) on Low.

**Done when:** all four scenes hold 60 frames per second on both computers as the game looks then, with room left for step 4.

### 3. Settings

- Four levels, for shadows, resolution and smoothed edges. There is no menu for them.
- [FSR](https://docs.godotengine.org/en/stable/tutorials/3d/resolution_scaling.html), which comes with Godot, draws fewer pixels and sharpens the result.
- A short test on the first start picks the level for 60 frames per second.

**Done when:** each setting is clearly faster than the next one up, and the test picks one that holds 60.

### 4. Look better

In this order, from the most effect for the least cost:

1. **Light:** contrast, colors, [shading in corners](https://godotengine.org/releases/4.8/) and small [contact shadows](https://godotengine.org/releases/4.8/), which came with Godot 4.8.
2. **Ground:** textures for snow, ice, bark, wood, earth and steel. Many objects share one texture. Tracks, craters and trodden snow are painted onto the ground once and kept.
3. **Models:** much more detail close by for vehicles, buildings and trees, now that distant ones are cheap, and some more for men.
4. **Battle effects:** smoke that spreads and drifts, flashes that fit each gun, and tracers. Each setting has a fixed limit on lights and on how finely smoke is drawn, and the closest come first. Smoke hides the same on every setting.

Textures are [loaded by distance](https://godotengine.org/releases/4.8/), also new in Godot 4.8, so that they fit on a modest card. They come from CC0 libraries such as [Poly Haven](https://polyhaven.com/license), and models from [scripts in this repo](assets.md).

**Done when:** Andrew likes how it looks, and all four scenes still reach the target on both computers.

## Left out

- **Ray tracing hardware and DLSS 5:** both need [RTX](https://www.igorslab.de/en/nvidia-dlss-5-war-thunder-neural-rendering/) cards. War Thunder has them as extras.
- **Changing to Dagor:** Godot has or can be given everything above, and the game would have to be rebuilt.
