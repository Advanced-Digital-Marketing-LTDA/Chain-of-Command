"""Makes the grounds beyond the Isthmus out of what `fetch.py` and `lines.py` have put in `g`.

`make.py <sheet>…` writes `<sheet>.covers.bin`, `<sheet>.heights.bin`, `<sheet>.overview.bin` and `<sheet>.lines.bin`.
"""

import json
import sys
import zlib
from pathlib import Path

import cv2
import numpy as np
from grid import SHEETS
from hand import NEWER_RAILWAYS, TOWNS
from scipy.ndimage import distance_transform_edt
from scipy.spatial import cKDTree

OUT = Path(__file__).parents[2] / "crates/simulation/isthmus"
EXTRACTS = ["finland", "karelia_republic", "murmansk_oblast", "leningrad_oblast"]
WOODS, OPEN, SWAMP, ICE, VILLAGE = range(5)
# How many metres a cover and a height stand for, and the side of a block.
PIXEL, NODE, BLOCK = 20, 80, 2000
CODES = {10: WOODS, 20: WOODS, 30: OPEN, 40: OPEN, 50: OPEN, 60: OPEN, 70: OPEN, 80: ICE, 90: SWAMP, 95: SWAMP, 100: OPEN}
# Further from a village than this a clearing was made in our time.
FIELDS_WITHIN = 2500
# Houses at a place of each kind, and how far around it they stand.
HOUSES = {"city": (0, 0), "town": (60, 700), "village": (26, 600), "hamlet": (10, 350), "suburb": (10, 350)}
FEW = (3, 150)


def deflate(data):
    return zlib.compress(data, 9)[2:-4]


def blocks(path, arrays):
    packed = [deflate(a) for a in arrays]
    begins = np.cumsum([0] + [len(b) for b in packed])
    path.write_bytes(np.array(begins, "<u4").tobytes() + b"".join(packed))


def extracts(sheet):
    ways, places = [], []
    for name in EXTRACTS:
        found = json.loads(Path(f"g/{name}-osm.json").read_text())[sheet.name]
        ways += found["ways"]
        places += found["places"]
    # The extracts overlap along the border.
    ways = {min(str(w["line"]), str(w["line"][::-1])): w for w in ways if len(w["line"]) > 1}
    places = {(str(p["at"]), p["kind"]): p for p in places}
    return list(ways.values()), list(places.values())


def thinned(line, metres):
    points = cv2.approxPolyDP(np.array(line, np.int32)[:, None], metres, False)[:, 0]
    return [[int(x), int(y)] for x, y in points]


def pieces_inside(sheet, line):
    """The parts of a line on the sheet, with the first point beyond its edge left out."""
    inside = [sheet.east <= x < sheet.east + sheet.wide and sheet.north <= y < sheet.north + sheet.deep for x, y in line]
    out, part = [], []
    for point, is_in in zip(line, inside):
        if is_in:
            part.append(point)
        elif part:
            out.append(part)
            part = []
    return [it for it in [*out, part] if len(it) > 1]


def joined(lines):
    """Lines that go on into each other where no third one comes in."""
    lines = {i: l for i, l in enumerate(lines)}
    ends = {}
    for i, l in lines.items():
        for end in (tuple(l[0]), tuple(l[-1])):
            ends.setdefault(end, []).append(i)
    inner = {tuple(p) for l in lines.values() for p in l[1:-1]}
    for point, here in ends.items():
        if len(here) != 2 or here[0] == here[1] or point in inner:
            continue
        a, b = lines[here[0]], lines[here[1]]
        a = a if tuple(a[-1]) == point else a[::-1]
        b = b if tuple(b[0]) == point else b[::-1]
        if tuple(a[-1]) != point or tuple(b[0]) != point or tuple(a[0]) == tuple(b[-1]):
            continue
        both = a + b[1:]
        old, gone = here
        lines[old] = both
        del lines[gone]
        for end in (tuple(both[0]), tuple(both[-1])):
            ends[end] = [old if i == gone else i for i in ends[end]]
    return list(lines.values())


def split_where_they_meet(lines):
    """So that roads which meet have a point at the end of both, which thinning leaves alone."""
    seen = {}
    for l in lines:
        for p in {tuple(p) for p in l}:
            seen[p] = seen.get(p, 0) + 1
    out = []
    for l in lines:
        part = [l[0]]
        for p in l[1:-1]:
            part.append(p)
            if seen[tuple(p)] > 1:
                out.append(part)
                part = [p]
        out.append([*part, l[-1]])
    return out


def near(shape, points, metres, sheet, step):
    """Which squares are within so many metres of one of these points."""
    empty = np.ones(shape, np.uint8)
    for x, y in points:
        c, r = int((x - sheet.east) // step), int((y - sheet.north) // step)
        if 0 <= r < shape[0] and 0 <= c < shape[1]:
            empty[r, c] = 0
    return cv2.distanceTransform(empty, cv2.DIST_L2, 5) * step <= metres


def covers(sheet, places):
    codes = np.load(f"g/{sheet.name}-cover20.npy")[::-1]
    table = np.full(256, ICE, np.uint8)
    for code, cover in CODES.items():
        table[code] = cover
    out = table[codes]
    homes = [p["at"] for p in places if p["kind"] != "locality"]
    if sheet.name != "petsamo":
        far = ~near(out.shape, homes, FIELDS_WITHIN, sheet, PIXEL)
        out[far & (out == OPEN)] = WOODS
    land = cv2.medianBlur(out, 5)
    return np.where((out == ICE) | (land == ICE), out, land).astype(np.uint8)


def with_lost_fields(sheet, out, places):
    """The fields of villages that were left after the war have grown over. Their people had cleared them."""
    rng = np.random.default_rng(1939)
    rough = cv2.resize(rng.random((out.shape[0] // 8 + 1, out.shape[1] // 8 + 1)).astype(np.float32), out.shape[::-1], interpolation=cv2.INTER_CUBIC)
    for p in places:
        metres = {"town": 900, "village": 700, "hamlet": 450}.get(p["kind"])
        if metres is None:
            continue
        x, y = p["at"]
        c, r = int((x - sheet.east) // PIXEL), int((y - sheet.north) // PIXEL)
        n = metres * 2 // PIXEL
        r0, r1, c0, c1 = max(r - n, 0), min(r + n, out.shape[0]), max(c - n, 0), min(c + n, out.shape[1])
        if r0 >= r1 or c0 >= c1:
            continue
        yy, xx = np.mgrid[r0:r1, c0:c1]
        is_field = np.hypot(yy - r, xx - c) * PIXEL < metres * (0.55 + 0.9 * rough[r0:r1, c0:c1])
        part = out[r0:r1, c0:c1]
        part[is_field & (part == WOODS)] = OPEN
    return out


def houses(sheet, out, places, roads):
    rng = np.random.default_rng(1940)
    legs = [np.linspace(a, b, max(int(np.hypot(b[0] - a[0], b[1] - a[1]) / 20), 1), endpoint=False) for l in roads for a, b in zip(l, l[1:])]
    along = cKDTree(np.concatenate(legs)) if legs else None
    found = []
    for p in places:
        if p["kind"] == "locality":
            continue
        count, metres = HOUSES.get(p["kind"], FEW)
        middle = np.array(p["at"], float)
        found.append(middle + rng.normal(0, metres / 2, (count, 2)))
    for x, y, metres in TOWNS.get(sheet.name, []):
        side = np.arange(-metres, metres, 42.0)
        gx, gy = np.meshgrid(side, side)
        grid = np.c_[gx.ravel(), gy.ravel()]
        grid = grid[np.hypot(*grid.T) < metres]
        found.append(grid + (x, y) + rng.uniform(-10, 10, grid.shape))
    at = np.concatenate(found) if found else np.zeros((0, 2))
    low = np.array([sheet.east, sheet.north]) + 30
    high = np.array([sheet.east + sheet.wide, sheet.north + sheet.deep]) - 30
    at = at[((at > low) & (at < high)).all(1)]
    if along is not None and len(at):
        # Beside a road, not on it, and no further from it than a farm is.
        for _ in range(3):
            away, which = along.query(at)
            way = at - along.data[which]
            way = np.where(away[:, None] < 0.5, [[1.0, 0.0]], way / np.maximum(away, 1e-3)[:, None])
            at = np.where((away < 24)[:, None], along.data[which] + way * 26, at)
    cover = out[((at[:, 1] - sheet.north) // PIXEL).astype(int), ((at[:, 0] - sheet.east) // PIXEL).astype(int)]
    at = at[(cover != ICE) & (cover != SWAMP)]
    drop = {b for _, b in cKDTree(at).query_pairs(20)} if len(at) else set()
    return [[int(x), int(y)] for i, (x, y) in enumerate(at) if i not in drop]


def heights(sheet, out):
    """The bare ground at the nodes: woods taken off, and water level."""
    step = 40
    d = np.load(f"g/{sheet.name}-dsm40.npy")[::-1].astype(np.float32)
    d = np.nan_to_num(d, nan=0.0)
    half = lambda m: cv2.resize(m.astype(np.float32), d.shape[::-1], interpolation=cv2.INTER_AREA)
    codes = np.load(f"g/{sheet.name}-cover20.npy")[::-1]
    tree, wet = half(codes == 10), half(out == ICE) > 0.5
    blur = lambda a, metres: cv2.GaussianBlur(a.astype(np.float32), (0, 0), metres / step)
    field = half((codes == 30) | (codes == 40) | (codes == 90)) > 0.8
    full = tree > 0.9
    away, at = distance_transform_edt(~field, return_indices=True)
    rim = full & (away > 2) & (away < 5)
    differs = np.where(rim, d - d[at[0], at[1]], 0)
    rim &= np.abs(differs) < 25
    whole = float(np.median(differs[rim])) if rim.any() else 0.0
    weight = blur(rim, 2500)
    canopy = (blur(differs * rim, 2500) + 0.02 * whole) / (weight + 0.02)
    print(sheet.name, "woods stand", round(whole, 1), "m over the fields beside them")
    g = d - np.clip(canopy, 0, 20) * blur(tree, 30)
    land = (~wet).astype(np.float32)
    g = blur(g * land, 60) / np.maximum(blur(land, 60), 1e-3)
    count, label, stats, _ = cv2.connectedComponentsWithStats(wet.astype(np.uint8), connectivity=8)
    flat = label.ravel()
    order = np.argsort(flat, kind="stable")
    values, begins = d.ravel()[order], np.searchsorted(flat[order], np.arange(count + 1))
    level = np.zeros(count, np.float32)
    steep = np.zeros(count, bool)
    for i in range(1, count):
        its = values[begins[i] : begins[i + 1]]
        level[i] = np.median(its)
        # A river, whose water falls along its way.
        steep[i] = np.subtract(*np.percentile(its, [90, 10])) > 2
    local = blur(d * wet, 200) / np.maximum(blur(wet, 200), 1e-3)
    water = np.where(steep[label], local, level[label])
    g = np.where(wet, water, g)
    nearest = distance_transform_edt(~wet, return_indices=True)[1]
    beside = cv2.dilate(wet.astype(np.uint8), np.ones((3, 3), np.uint8)) > 0
    g = np.where(beside & ~wet, np.maximum(g, water[nearest[0], nearest[1]] + 0.3), g)
    # A node is a corner of four squares.
    g = np.pad(g, 1, mode="edge")
    node = (g[:-1, :-1] + g[1:, :-1] + g[:-1, 1:] + g[1:, 1:]) / 4
    node = node[:: NODE // step, :: NODE // step]
    print(sheet.name, "from", round(float(node.min())), "to", round(float(node.max())), "m")
    # Nothing lies below the sea but the pits of our time.
    return np.round(node * 10).clip(0, 8000).astype(np.int32)


def folded(a):
    d = a.copy()
    d[:, 1:] = a[:, 1:] - a[:, :-1]
    d[1:, 0] = a[1:, 0] - a[:-1, 0]
    d[1:, 1:] -= d[:-1, 1:]
    d = d.astype("<i2")
    z = ((d << 1) ^ (d >> 15)).astype("<u2")
    return (z & 255).astype(np.uint8).tobytes() + (z >> 8).astype(np.uint8).tobytes()


def is_older_than_the_war(sheet, way):
    if way["what"] != "railway":
        return True
    middle = way["line"][len(way["line"]) // 2]
    return all(near_line(middle, l) > 1500 for l in NEWER_RAILWAYS.get(sheet.name, []))


def near_line(p, line):
    best = np.inf
    for a, b in zip(line, line[1:]):
        a, b = np.array(a, float), np.array(b, float)
        t = np.clip(np.dot(p - a, b - a) / max(np.dot(b - a, b - a), 1), 0, 1)
        best = min(best, float(np.hypot(*(a + t * (b - a) - p))))
    return best


def once(lines):
    """Double tracks are drawn as one."""
    kept, tree = [], None
    for l in sorted(lines, key=lambda l: -sum(np.hypot(b[0] - a[0], b[1] - a[1]) for a, b in zip(l, l[1:]))):
        points = np.concatenate([np.linspace(a, b, max(int(np.hypot(b[0] - a[0], b[1] - a[1]) / 30), 1), endpoint=False) for a, b in zip(l, l[1:])])
        if tree is not None and (tree.query(points)[0] < 60).mean() > 0.7:
            continue
        kept.append(l)
        tree = cKDTree(points if tree is None else np.r_[tree.data, points])
    return kept


def paved(ways, roads):
    """The numbers of the roads that are main roads today."""
    main = [w["line"] for w in ways if w["what"] == "road" and w["kind"] in ("trunk", "primary")]
    along = lambda l, step: np.concatenate([np.linspace(a, b, max(int(np.hypot(b[0] - a[0], b[1] - a[1]) / step), 2)) for a, b in zip(l, l[1:])])
    tree = cKDTree(np.concatenate([along(l, 10) for l in main if len(l) > 1]))
    return [i for i, l in enumerate(roads) if (tree.query(along(l, 20))[0] < 12).mean() > 0.95]


def main(name):
    sheet = SHEETS[name]
    ways, places = extracts(sheet)
    out = covers(sheet, places)
    if name != "south":
        out = with_lost_fields(sheet, out, places)
    lines = {}
    for what, metres in (("road", 9), ("railway", 9), ("river", 12)):
        its = [w["line"] for w in ways if w["what"] == what and is_older_than_the_war(sheet, w)]
        its = [p for l in its for p in pieces_inside(sheet, l)]
        its = split_where_they_meet(joined(its)) if its else []
        its = [thinned(l, metres) for l in its]
        its = [l for l in its if len(l) > 1 and l[0] != l[-1]]
        lines[what + "s"] = once(its) if what == "railway" and its else its
    lines["paved"] = paved(ways, lines["roads"])
    lines["houses"] = houses(sheet, out, places, lines["roads"] + lines["railways"])
    built = np.zeros(out.shape, np.uint8)
    for x, y in lines["houses"]:
        cv2.circle(built, (int((x - sheet.east) // PIXEL), int((y - sheet.north) // PIXEL)), 1, 1, -1)
    out[(built > 0) & (out != ICE) & (out != SWAMP)] = VILLAGE
    print(name, {k: (len(v), sum(map(len, v)) if k not in ("houses", "paved") else 0) for k, v in lines.items()})
    print(name, "covers", (np.bincount(out.ravel(), minlength=5) / out.size).round(3))
    side = BLOCK // PIXEL
    blocks(OUT / f"{name}.covers.bin", [out[y : y + side, x : x + side].tobytes() for y in range(0, out.shape[0], side) for x in range(0, out.shape[1], side)])
    # 100 metres to a pixel, with so much of each cover that lies in it.
    wide = 5
    parts = out.reshape(out.shape[0] // wide, wide, out.shape[1] // wide, wide)
    many = np.stack([(parts == k).sum((1, 3)) for k in range(5)])
    many[VILLAGE] *= 3
    (OUT / f"{name}.overview.bin").write_bytes(deflate(many.argmax(0).astype(np.uint8).tobytes()))
    node = heights(sheet, out)
    side = BLOCK // NODE
    blocks(OUT / f"{name}.heights.bin", [folded(node[y : y + side + 1, x : x + side + 1]) for y in range(0, node.shape[0] - 1, side) for x in range(0, node.shape[1] - 1, side)])
    (OUT / f"{name}.lines.bin").write_bytes(deflate(json.dumps(lines, separators=(",", ":")).encode()))
    print(name, {p.name.split(".")[1]: round(p.stat().st_size / 1e6, 2) for p in OUT.glob(f"{name}.*.bin")}, "MB", flush=True)
    colors = np.array([[60, 110, 60], [170, 215, 225], [190, 140, 150], [230, 200, 150], [160, 90, 90]], np.uint8)
    picture = colors[out].copy()
    for what, color, thick in (("rivers", (255, 80, 0), 1), ("roads", (40, 40, 200), 2), ("railways", (0, 0, 0), 4)):
        for l in lines[what]:
            cv2.polylines(picture, [np.array([((x - sheet.east) / PIXEL, (y - sheet.north) / PIXEL) for x, y in l], np.int32)], False, color, thick)
    picture = picture[::-1]
    cv2.imwrite(f"{name}.png", cv2.resize(picture, None, fx=0.25, fy=0.25, interpolation=cv2.INTER_AREA))


if __name__ == "__main__":
    for name in sys.argv[1:] or SHEETS:
        main(name)
