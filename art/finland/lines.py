"""Takes roads, railways, rivers and places for every sheet out of extracts of OpenStreetMap.

It reads `<extract>-latest.osm.pbf` for each of them and writes `g/<extract>-osm.json`, in metres on each sheet.
"""

import json
from pathlib import Path

import osmium
from grid import EXTRACTS, SHEETS

ROADS = {"trunk", "primary", "secondary", "tertiary", "unclassified"}
RAILWAYS = {"rail", "disused", "abandoned"}
PLACES = {"city", "town", "village", "hamlet", "isolated_dwelling", "farm", "locality", "suburb"}
NAMES = ("name", "name:fi", "old_name", "old_name:fi", "alt_name", "alt_name:fi")
BOXES = {name: sheet.box() for name, sheet in SHEETS.items()}
TO = {name: sheet.to_xy() for name, sheet in SHEETS.items()}


def wanted(tags):
    if tags.get("highway") in ROADS:
        return "road"
    if tags.get("railway") in RAILWAYS and "service" not in tags:
        return "railway"
    if tags.get("waterway") in ("river", "canal"):
        return "river"
    return None


def main(extract):
    out = {name: {"ways": [], "places": []} for name in SHEETS}
    keys = osmium.filter.KeyFilter("highway", "railway", "waterway", "place")
    for it in osmium.FileProcessor(f"{extract}-latest.osm.pbf").with_locations().with_filter(keys):
        if it.is_node():
            if it.tags.get("place") not in PLACES:
                continue
            points, what = [(it.lon, it.lat)], "place"
        elif it.is_way():
            what = wanted(it.tags)
            if what is None:
                continue
            points = [(n.lon, n.lat) for n in it.nodes if n.location.valid()]
        else:
            continue
        for name, (south, west, north, east) in BOXES.items():
            if not any(south <= lat <= north and west <= lon <= east for lon, lat in points):
                continue
            xs, ys = TO[name].transform(*zip(*points))
            line = [[round(x), round(y)] for x, y in zip(xs, ys)]
            if what == "place":
                names = {key: it.tags[key] for key in NAMES if key in it.tags}
                out[name]["places"].append({"kind": it.tags["place"], "at": line[0], **names})
            else:
                kind = it.tags.get("highway") or it.tags.get("railway") or it.tags.get("waterway")
                out[name]["ways"].append({"what": what, "kind": kind, "name": it.tags.get("name", ""), "line": line})
    for name, found in out.items():
        print(extract, name, len(found["ways"]), len(found["places"]), flush=True)
    Path(f"g/{extract}-osm.json").write_text(json.dumps(out))


if __name__ == "__main__":
    for name in EXTRACTS:
        main(name)
