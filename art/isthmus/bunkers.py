"""Bunkers of the line whose place is on OpenStreetMap, on the grid of the game."""

import json
import re
from urllib.parse import urlencode
from urllib.request import Request, urlopen

from grid import to_xy
from hand import SUMMA

SERVER = "https://overpass.private.coffee/api/interpreter"
AREA = "60.45,28.9,60.70,30.55"
# Their names on the line. From 41 on, those of Salmenkaita weren't finished.
OF_THE_LINE = re.compile(r"\b(Hy|Ka|Ка|Le|Sj|SJ|Su|Mu|Mä|La|Ki|Sa|Ke|Tai)\s*-?\s*(\d+)")
UNNAMED = ("Патониеми", "Alcazar")
UNFINISHED = {"Mä": range(41, 54)}

asks = f'[out:json][timeout:25];(node["military"="bunker"]({AREA});way["military"="bunker"]({AREA}););out center tags;'
request = Request(f"{SERVER}?{urlencode({'data': asks})}", headers={"User-Agent": "isthmus-ground"})
with urlopen(request, timeout=60) as answer:
    elements = json.load(answer)["elements"]
found = {}
for it in elements:
    at = it.get("center", it)
    tags = it["tags"]
    names = " ".join(tags.get(key, "") for key in ("name", "name:fi", "name:en"))
    is_named = OF_THE_LINE.search(names)
    if is_named:
        piece = is_named[1].replace("Ка", "Ka").replace("SJ", "Sj")
        number = int(is_named[2])
        if number in UNFINISHED.get(piece, ()):
            continue
        name = f"{piece}{number}" + ("b" if f"{number}b" in names else "")
    elif any(other in names for other in UNNAMED):
        name = next(other for other in UNNAMED if other in names).replace("Патониеми", "Patoniemi")
    else:
        continue
    east, north = to_xy.transform(at["lon"], at["lat"])
    # Summa's own ground has its own.
    if 0 <= east - SUMMA[0] < 7_000 and 0 <= north - SUMMA[1] < 6_000:
        continue
    found[name] = [round(east), round(north)]
kept = [{"name": name, "at": at} for name, at in sorted(found.items())]
with open("g/bunkers.json", "w") as file:
    file.write("[\n" + ",\n".join(json.dumps(it, ensure_ascii=False) for it in kept) + "\n]\n")
print(len(kept), "bunkers")
