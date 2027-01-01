"""Writes what lies beyond the Isthmus by name: places, borders, trenches and straits, from `hand.py` and the villages in `g`."""

import json
from pathlib import Path

from grid import SHEETS
from hand import BORDERS, NAMES, NOT_A_NAME, ROADS, SPELLED, STRAITS, TRENCHES
from make import OUT, extracts

SIZES = {"city": 2, "town": 1, "village": 1, "suburb": 0, "hamlet": 0}


def name_of(place):
    for key in ("name:fi", "old_name:fi", "name"):
        name = place.get(key, "").split(";")[0].split(" - ")[0].strip()
        if name and all(ord(c) < 0x250 for c in name):
            return SPELLED.get(name, name)
    return None


def main():
    names = [{"name": a, "at": [b, c], "size": d, "kind": k} for a, b, c, d, k in NAMES]
    for sheet in SHEETS.values():
        _, places = extracts(sheet)
        for p in sorted(places, key=lambda p: -SIZES.get(p["kind"], -1)):
            name, size = name_of(p), SIZES.get(p["kind"])
            x, y = p["at"]
            is_on = sheet.east <= x < sheet.east + sheet.wide and sheet.north <= y < sheet.north + sheet.deep
            # Farms have no name on the map, and a name put in by hand is not there twice.
            if name is None or size is None or not is_on or name in NOT_A_NAME:
                continue
            if any(n["name"] == name and abs(n["at"][0] - x) + abs(n["at"][1] - y) < 8000 for n in names):
                continue
            names.append({"name": name, "at": [x, y], "size": size, "kind": "Place"})
    hand = {"names": names, "borders": BORDERS, "trenches": TRENCHES, "roads": ROADS, "straits": STRAITS}
    text = json.dumps(hand, ensure_ascii=False, separators=(",", ":"))
    (OUT / "beyond.json").write_text(text.replace("},{", "},\n{") + "\n")
    print(len(names), "names")


if __name__ == "__main__":
    main()
