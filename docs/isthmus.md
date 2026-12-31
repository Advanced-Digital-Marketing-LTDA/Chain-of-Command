# The ground of the Isthmus

The Karelian Isthmus as it was in 1939, one to one: 140 km from west to east and 92 km from south to north, from the Gulf of Finland to Lake Ladoga, with Viipuri and the old border. This is step 5 of [the full Winter War](winter-war-plan.md).

The [war](sectors.md) is fought on it. "Walk the Isthmus" on the first screen leads there without the war.

## What is on it

| What | How much | From |
| --- | --- | --- |
| Heights | One every 40 m | Copernicus, measured from 2010 on. Where woods stand, the height of the trees is taken off. |
| Woods, fields, swamps and water | One square every 10 m | The Finnish economic maps, and at Taipale the army's. Where those don't reach, today's land cover. |
| Roads | 2,677 km | The army's maps |
| Railways | 321 km | The army's maps |
| Houses | 17,401 | The army's maps |
| Trenches | 223 km, besides Summa's | Points put in by hand along the Mannerheim Line. Between them a program looks for dry ground. |
| Bunkers | 81 on their real spots and 19 more, besides Summa's | The spots are from OpenStreetMap. The 19 are known to have stood in a part of the line and are spread along its trenches |
| Names | 183 | The army's maps |

- **Summa keeps the ground it has**, trees and houses included. Its roads lead on into those around it, and its height goes over into the real height within 500 m.
- **Water freezes on fixed days**, [listed below](#ice), in the war. On the walk it is frozen everywhere.
- **Thirty-one short roads and one strait** are put in by hand, where the maps leave a gap between a town and its road or draw water as land.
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

## The lines behind the main line

On 15 February 1940 Mannerheim [allowed II Corps to leave the main line](https://talvisota.fi/api/wp/v2/pages/1651). The game has two lines behind it, with trenches and no bunkers. Their courses follow the places that the sources name, and a program looks for dry ground between those.

| Line | Stretch of trench | Length |
| --- | --- | --- |
| Intermediate | Sommee | 14.6 km |
| Intermediate | Näykkijärvi | 18.7 km |
| Rear | Viipuri | 7.7 km |
| Rear | Tali | 16.2 km |
| Rear | Kuparsaari | 2.1 km |
| Rear | Behind Heinjoki | 14.1 km |
| Rear | Äyräpää | 10.7 km |

- **The intermediate line** ran from the southern shore of the Bay of Viipuri over Näykkijärvi and Muolaa to [Salmenkaita](https://fi.wikipedia.org/wiki/Mannerheim-linja).
- **The rear line** was proposed on 21 February, prepared from the 23rd and [taken on the 27th](https://talvisota.fi/api/wp/v2/pages/1651). It ran from Viipuri over Tali and Kuparsaari to Äyräpää and Vuosalmi.
- Both were much weaker than the main line.

## Ice

Nobody crosses open water. Each kind of water freezes on one day for men, and on a later one for tanks and trucks:

| Water | Bears men from | Bears tanks and trucks from |
| --- | --- | --- |
| Lakes | 15 December 1939 | 1 January 1940 |
| The Vuoksi, Suvanto and the Taipale, where the current is | 25 December 1939 | 20 January 1940 |
| The Gulf of Finland, the Bay of Viipuri and Lake Ladoga | 15 January 1940 | 23 February 1940 |

- **What the sources say:** the Soviets [crossed the ice of Suvanto at Kelja](https://en.wikipedia.org/wiki/Battle_of_Kelja) on 25 December. The sea [began to freeze at the end of December](https://en.wikipedia.org/wiki/Naval_warfare_in_the_Winter_War). In late February the ice of the Bay of Viipuri [bore heavy tanks](https://en.wikipedia.org/wiki/Battle_of_Vyborg_Bay_(1940)).
- **What is set by the game:** the days for the lakes, the day on which the sea bears men, and the day on which the Vuoksi bears tanks.
- **Bridges:** the Finns blow them up behind them, so only the Finns get over open water. So the Soviets can't attack over the Taipale before 25 December.

## Sources

- **Maps:** Topografinen kartta and Taloudellinen kartta 1:100,000 of [Maanmittauslaitos](https://vanhatpainetutkartat.maanmittauslaitos.fi/karjalankartat/info_lueminut.pdf). It asks for this text: "Tämän karttatuotteen digitoimisen ovat rahoittaneet Karjalan Kulttuurisäätiö, Genimap Oy, Maanmittauslaitos, Lappeenrannan kaupunki, Imatran kaupunki ja Joutsenon kunta. Skannaustyön ovat suorittaneet Imitsi Oy ja Topografikunta. ©Maanmittauslaitos ja Puolustusvoimien Tiedustelulaitos." Selling a game made with them needs its permission.
- **Heights:** [Copernicus GLO-30](https://dataspace.copernicus.eu/explore-data/data-collections/copernicus-contributing-missions/collections-description/COP-DEM). Produced using Copernicus WorldDEM-30 © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018, provided under COPERNICUS by the European Union and ESA; all rights reserved.
- **Today's land cover:** [ESA WorldCover 2021](https://esa-worldcover.org/), CC BY 4.0. © ESA WorldCover project / Contains modified Copernicus Sentinel data (2021) processed by ESA WorldCover consortium.
- **The line and how many bunkers it had:** [Mannerheim-linja](https://fi.wikipedia.org/wiki/Mannerheim-linja).
- **Where the bunkers stand:** © [OpenStreetMap contributors](https://www.openstreetmap.org/copyright). `crates/simulation/isthmus/bunkers.json` is taken from it and is available under the [Open Database License](https://opendatacommons.org/licenses/odbl/1-0/).
