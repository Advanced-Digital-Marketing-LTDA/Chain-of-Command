# How the game should look: Andrew's answers

On 2 January 2027 Andrew moved better graphics up, so that the game "feels more like an actual shooter than just a polygon map", and answered these questions. What looks worst today, in Andrew's words: "everything just looks like polygon models. It looks like it's a cartoon or something."

| | Question | Answer |
| --- | --- | --- |
| 1 | Style | Natural, like a photo |
| 2 | Textures | Free CC0 photographs (Poly Haven, ambientCG). Andrew left this one to Claude. |
| 3 | Models | Our scripts, plus free CC0 models where good ones exist |
| 4 | Download size | Up to 2 GB |
| 5 | Which view first | First person |
| 6 | Which place first | Everywhere at once, in smaller steps |
| 7 | Speed on Andrew's computer | 60 frames per second, as pretty as possible |
| 8 | Dips, mounds and snowdrifts | Real cover for the player and the AI |
| 9 | Shell craters | Real holes to lie in |
| 10 | Woods | Dense, often under 50 m of sight. The AI sees no further through trees than the player. |
| 11 | Trees hit by shells | Break, fall and stay there |
| 12 | Boulders, stumps and fallen trunks | Stop bullets and give cover |
| 13 | Footprints, ski and tank tracks | Fade after a few minutes |
| 14 | Trenches | Narrow, deep and zigzag, with firing steps and dugouts |
| 15 | Houses | Some can be entered, and there are many kinds that fit the time |
| 16 | Houses under fire | Break in stages, then burn |
| 17 | Nights | Very dark, lit by flares and fires |
| 18 | Flares | Both sides fire them, and everyone sees further |
| 19 | Snowstorms | Heavy, hiding almost everything |
| 20 | Men | Movement, faces and uniforms, and more different men: all of it, in phases |
| 21 | Blood | Little. Later the same day Andrew asked for more blood on clothes and snow. |
| 22 | How men fall | Not answered. Claude's pick: with physics, each time differently |
| 23 | Tank damage | Lost tracks, holes, fire, sometimes a blown-off turret |
| 24 | Explosions | Real ones: mostly earth, snow and smoke, with a short flash |
| 25 | What looks worst | The cartoon look, quoted above |

Andrew added that foxholes are coming and need a good-looking model.

## Phases

The order is Claude's pick. Each phase ends with a build.

1. **No more cartoon:** photographs on everything, new trees, natural light, a foxhole. This one is built.
2. **Ground:** dips, drifts and craters that give cover, deep trenches, dense woods with boulders, stumps and fallen trunks, and the same limits on sight for the AI. Trees break.
3. **Buildings:** many kinds of houses of the 1930s, some to walk into, which break in stages and burn.
4. **Men:** how they move and fall, then faces and uniforms, then more different men.
5. **Battle:** tank damage, explosions, flares, snowstorms and tracks that fade.

## How phase 1 works

- **Photographs:** `art/textures.py` packs 13 surfaces from Poly Haven into two pictures. Each changes the color that a model already has, so one photograph of steel does for every paint. `surfaces.gdshaderinc` reads them.
- **Models:** `art/models.py` gives every part its surface and the direction of its grain.
- **Trees:** `art/trees.py` puts whole branches together from photographs of real twigs. There are three steps: about 1,000, 230 and 6 triangles. The last one is a picture of the first.
- **Ground:** `LandMesh.GROUNDS` says how trodden, icy and overgrown each kind of ground is, and `snow.gdshader` shows it. `LandMesh.open_ground` cuts holes into it.
- **Modest computers:** the global shader uniform `fine_detail` and `Daylight.fine_light` turn the extra work off.
