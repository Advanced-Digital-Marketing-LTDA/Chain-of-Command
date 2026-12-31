# The ground of the Isthmus

The Karelian Isthmus as it was in 1939, one to one: 140 km from west to east and 92 km from south to north, from the Gulf of Finland to Lake Ladoga, with Viipuri and the old border. This is step 5 of [the full Winter War](winter-war-plan.md).

"Walk the Isthmus" on the first screen leads there. The war comes to it in step 6.

## What is on it

| What | How much | From |
| --- | --- | --- |
| Heights | One every 40 m | Copernicus, measured from 2010 on. Where woods stand, the height of the trees is taken off. |
| Woods, fields, swamps and water | One square every 10 m | The Finnish economic maps, and at Taipale the army's. Where those don't reach, today's land cover. |
| Roads | 2,677 km | The army's maps |
| Railways | 321 km | The army's maps |
| Houses | 17,401 | The army's maps |
| Trenches | 139 km, besides Summa's | Points put in by hand along the Mannerheim Line. Between them a program looks for dry ground. |
| Bunkers | 81 on their real spots and 19 more, besides Summa's | The spots are from OpenStreetMap. The 19 are known to have stood in a part of the line and are spread along its trenches |
| Names | 183 | The army's maps |

- **Summa keeps the ground it has**, trees and houses included. Its roads lead on into those around it, and its height goes over into the real height within 500 m.
- **Water is frozen everywhere**, the sea and Lake Ladoga too, until step 6 brings the [dates on which it froze](winter-war-plan.md#6-the-war-on-the-isthmus).
- **Lakes lie as high as they do today.**
- In front of every trench, trees and houses are gone for 52 m, as in Summa.

## How the game uses it

- **Size:** all of it is in the game and takes 7 MB. It is packed in squares of 2 km, which are unpacked when someone first comes near.
- **Loading:** three threads prepare the ground in pieces of 100 m, the nearest first, up to 660 m around the player. So there is no loading screen, even at 240 times the normal speed.
- **The view:** one sees 10 km on a clear day. Beyond 660 m the ground is drawn in simpler squares of 2 km: hills, woods as high as their trees, lakes and shores, without single trees, houses or roads. Haze closes the view at 11 km. Past the edge of the map, the ground goes on as in a mirror.
- **Exact places:** everything is drawn from a point near the player. The point moves along once the player is 3.5 km from it.
- **Marching:** a click on the big map, or the arrow keys and Enter, finds the fastest way on skis, along the roads where that is faster. Summa to Taipale takes 15 hours, which are 4 minutes at 240 times the normal speed.
- Nobody walks through houses, bunkers or trees.

The rules are in `crates/simulation/src/isthmus`, and the scripts that made the ground are in [art/isthmus](../art/isthmus/README.md).

## Sources

- **Maps:** Topografinen kartta and Taloudellinen kartta 1:100,000 of [Maanmittauslaitos](https://vanhatpainetutkartat.maanmittauslaitos.fi/karjalankartat/info_lueminut.pdf). It asks for this text: "Tämän karttatuotteen digitoimisen ovat rahoittaneet Karjalan Kulttuurisäätiö, Genimap Oy, Maanmittauslaitos, Lappeenrannan kaupunki, Imatran kaupunki ja Joutsenon kunta. Skannaustyön ovat suorittaneet Imitsi Oy ja Topografikunta. ©Maanmittauslaitos ja Puolustusvoimien Tiedustelulaitos." Selling a game made with them needs its permission.
- **Heights:** [Copernicus GLO-30](https://dataspace.copernicus.eu/explore-data/data-collections/copernicus-contributing-missions/collections-description/COP-DEM). Produced using Copernicus WorldDEM-30 © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018, provided under COPERNICUS by the European Union and ESA; all rights reserved.
- **Today's land cover:** [ESA WorldCover 2021](https://esa-worldcover.org/), CC BY 4.0. © ESA WorldCover project / Contains modified Copernicus Sentinel data (2021) processed by ESA WorldCover consortium.
- **The line and how many bunkers it had:** [Mannerheim-linja](https://fi.wikipedia.org/wiki/Mannerheim-linja).
- **Where the bunkers stand:** © [OpenStreetMap contributors](https://www.openstreetmap.org/copyright). `crates/simulation/isthmus/bunkers.json` is taken from it and is available under the [Open Database License](https://opendatacommons.org/licenses/odbl/1-0/).
