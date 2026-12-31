"""Packs the ground for the game: covers, heights, lines and places."""

import json, zlib
import numpy as np, cv2
from pathlib import Path
from grid import *
from hand import *
from taipale import cover
from skimage.graph import MCP_Geometric
from skimage.morphology import skeletonize
from scipy.spatial import cKDTree

OUT = Path(__file__).parents[2] / "crates/simulation/isthmus"
OUT.mkdir(exist_ok=True)
H, W = DEEP // 10, WIDE // 10
P = lambda pts: np.round([(e * 100, (92 - n) * 100) for e, n in pts]).astype(np.int32)
q = np.load("g/areas10.npy")
# Taipale from the army map
e, n, w, h = 112000, 52000, 12000, 17000
r = slice((DEEP - n - h) // 10, (DEEP - n) // 10)
c = slice(e // 10, (e + w) // 10)
o = cover(e, n, w, h) > 0
s = q[r, c].copy()
sw = np.zeros_like(q)
cv2.fillPoly(sw, [P(TERENTTILANSUO), P(PAHASILLANSUO)], 1)
rough = cv2.resize(
    np.random.default_rng(1939).random((h // 200, w // 200)).astype(np.float32),
    (w // 10, h // 10),
    interpolation=cv2.INTER_CUBIC,
)
sw[r, c] = cv2.GaussianBlur(sw[r, c].astype(np.float32), (0, 0), 14) + (rough - 0.5) * 0.5 > 0.5
xs = np.arange(c.start, c.stop) * 10
seam = (xs > 115000) & (xs < 118300)
bog = ((s == 2) & ~seam[None]) | (sw[r, c] > 0)
s = np.where(s == 3, 3, np.where(bog, 2, np.where(o, 1, 0)))
s = cv2.medianBlur(s.astype(np.uint8), 5)
q[r, c] = np.where(q[r, c] == 3, 3, s)
# roads
sk = np.load("g/roads10.npy").copy()
L = np.load("g/lines10.npz")
cost = np.where(L["red"] > 0, 1.0, np.where(L["black"] >= 2, 2.0, 12.0)).astype(np.float32)
cost[q == 3] = 60
e0, n0 = SUMMA
R = slice((DEEP - n0 - 6000) // 10, (DEEP - n0) // 10)
C = slice(e0 // 10, (e0 + 7000) // 10)
sk[R, C] = False
exits = [(3900, -10), (6000, -10), (1700, 6010), (5100, 6010), (-10, 700), (7010, 600)]
cost[R, C] = 1e4
leave = [((DEEP - n0 - y) // 10, (e0 + x) // 10) for x, y in exits]
for x, y in exits:
    a = ((DEEP - n0 - y) // 10, (e0 + x) // 10)
    y0, x0 = a[0] - 350, a[1] - 350
    box = sk[y0 : y0 + 701, x0 : x0 + 701]
    g = MCP_Geometric(cost[y0 : y0 + 701, x0 : x0 + 701])
    cu, _ = g.find_costs([(350, 350)])
    t = np.argwhere(box)
    i = cu[box].argmin()
    for u, v in g.traceback(t[i]):
        sk[y0 + u, x0 + v] = True
    print("exit", x, y, "joined after", int(cu[box][i]))
sk = skeletonize(cv2.morphologyEx(sk.astype(np.uint8), cv2.MORPH_CLOSE, np.ones((3, 3), np.uint8)) > 0)


def trace(sk):
    pts = set(map(tuple, np.argwhere(sk)))
    N = lambda p: [
        (p[0] + a, p[1] + b)
        for a in (-1, 0, 1)
        for b in (-1, 0, 1)
        if (a or b) and (p[0] + a, p[1] + b) in pts
    ]

    def nb(p):  # no shortcut across a corner
        l = N(p)
        return [
            m for m in l if m[0] == p[0] or m[1] == p[1] or not ((m[0], p[1]) in pts or (p[0], m[1]) in pts)
        ]

    A = {p: nb(p) for p in pts}
    nodes = {p for p in pts if len(A[p]) != 2}
    seen = set()
    out = []
    for p in nodes:
        for m in A[p]:
            if (p, m) in seen:
                continue
            line = [p, m]
            seen.add((p, m))
            while line[-1] not in nodes:
                nx = [k for k in A[line[-1]] if k != line[-2]]
                if not nx:
                    break
                line.append(nx[0])
            seen.add((line[-1], line[-2]))
            out.append((line, (len(A[p]) == 1) + (len(A[line[-1]]) == 1)))
    return out


def km(l):
    return sum(np.hypot(*np.subtract(a, b)) for a, b in zip(l, l[1:])) / 100


for _ in range(2):
    lines = trace(sk)
    for l, ends in lines:
        if any(np.hypot(p[0] - u, p[1] - v) < 5 for p in (l[0], l[-1]) for u, v in leave):
            continue
        if ends and km(l) < 0.3:
            for p in l[1:-1] if ends == 1 else l:
                sk[p] = False
            if ends == 1:
                for p in (l[0], l[-1]):
                    if sk[max(p[0] - 1, 0) : p[0] + 2, max(p[1] - 1, 0) : p[1] + 2].sum() <= 1:
                        sk[p] = False
    sk = skeletonize(sk)
lines = [l for l, _ in trace(sk)]


def simple(xy, tol):
    a = cv2.approxPolyDP(np.array(xy, np.int32)[:, None], tol, False)[:, 0]
    return [[int(x), int(y)] for x, y in a]


def smooth(xy):
    a = np.array(xy, float)
    if len(a) < 5:
        return a
    b = a.copy()
    k = np.array([1, 2, 3, 2, 1]) / 9.0
    for i in (0, 1):
        b[2:-2, i] = np.convolve(a[:, i], k, "valid")
    return b


roads = [simple(smooth([(x * 10 + 5, DEEP - y * 10 - 5) for y, x in l]), 7) for l in lines]
roads = [r_ for r_ in roads if len(r_) > 1]
for x, y in [
    (3900, 0),
    (6000, 0),
    (1700, 6000),
    (5100, 6000),
    (0, 700),
    (7000, 600),
]:  # exactly to where Summa's own roads end
    at = np.array([e0 + x, n0 + y])
    far, l, first = min(
        (float(np.hypot(*(np.array(l[k]) - at))), i, k) for i, l in enumerate(roads) for k in (0, -1)
    )
    assert far < 40, far
    roads[l] = [at.tolist()] + roads[l] if first == 0 else roads[l] + [at.tolist()]
print("roads", len(roads), "points", sum(map(len, roads)), "km", round(sum(map(km, lines))))
rails = {k: simple(smooth(v), 7) for k, v in json.load(open("g/rails.json")).items()}
rgb = np.load("g/topo5.npy", mmap_mode="r")
rivers = []
for pts in RIVERS:
    line = []
    for (ea, na), (eb, nb_) in zip(pts, pts[1:]):
        x0 = int((min(ea, eb) - 0.6) * 1000)
        y0 = int((min(na, nb_) - 0.6) * 1000)
        w_ = int(abs(ea - eb) * 1000 + 1200)
        h_ = int(abs(na - nb_) * 1000 + 1200)
        u = (x0 + 160) // 5
        v = (DEEP - (y0 + h_ - 35)) // 5
        s_ = np.asarray(rgb[v : v + h_ // 5, u : u + w_ // 5]).astype(np.int16)
        blue = s_[..., 2] > s_[..., 0] - 12
        dark = s_.max(2) < 150
        cst = np.where(blue & dark, 1.0, np.where(blue, 1.5, np.where(dark, 4.0, 9.0)))
        f = lambda e_, n_: (
            min(int((y0 + h_ - n_ * 1000) / 5), cst.shape[0] - 1),
            min(int((e_ * 1000 - x0) / 5), cst.shape[1] - 1),
        )
        g = MCP_Geometric(cst)
        g.find_costs([f(ea, na)], [f(eb, nb_)])
        line += [(x0 + x * 5 + 2, y0 + h_ - y * 5 - 2) for y, x in g.traceback(f(eb, nb_))]
    rivers.append(simple(line, 5))
# rivers stay out of Summa's own ground
inside = lambda x, y: e0 < x < e0 + 7000 and n0 < y < n0 + 6000
rivers = [[p for p in l if not inside(*p)] for l in rivers]
rivers[0] = [[e0 + 4500, n0]] + rivers[0]
# houses beside fields, not in the swamps, not on a road
hs = np.load("g/houses.npy")
near_open = cv2.dilate((q == 1).astype(np.uint8), np.ones((13, 13), np.uint8)) > 0
r_ = ((DEEP - hs[:, 1]) / 10).astype(int).clip(0, H - 1)
c_ = (hs[:, 0] / 10).astype(int).clip(0, W - 1)
hs = hs[near_open[r_, c_] & (q[r_, c_] < 2)]
dense = []


def thick(l, step=5.0):
    l = np.array(l, float)
    return np.concatenate(
        [np.linspace(a, b, max(int(np.hypot(*(b - a)) / step), 1), endpoint=False) for a, b in zip(l, l[1:])]
    )


rt = np.concatenate([thick(l) for l in roads + list(rails.values())])
tree = cKDTree(rt)
for _ in range(3):
    d, i = tree.query(hs)
    m = d < 14
    way = hs[m] - rt[i[m]]
    l = np.maximum(np.hypot(*way.T), 1e-3)[:, None]
    way = np.where(l < 0.5, [[1.0, 0.0]], way / l)
    hs[m] = rt[i[m]] + way * 15
rng = np.random.default_rng(1939)
for t in TOWNS:
    m = np.zeros((H, W), np.uint8)
    cv2.fillPoly(m, [P(t)], 1)
    y, x = np.nonzero(m)
    gx, gy = np.meshgrid(
        np.arange(x.min() * 10, x.max() * 10, 38.0), np.arange(DEEP - y.max() * 10, DEEP - y.min() * 10, 38.0)
    )
    p = np.c_[gx.ravel(), gy.ravel()] + rng.uniform(-9, 9, (gx.size, 2))
    k = m[((DEEP - p[:, 1]) / 10).astype(int), (p[:, 0] / 10).astype(int)] > 0
    p = p[k & (q[((DEEP - p[:, 1]) / 10).astype(int), (p[:, 0] / 10).astype(int)] != 3)]
    hs = np.r_[hs, p[tree.query(p)[0] > 13]]
hs = hs[~np.array([inside(*p) for p in hs])]
pairs = cKDTree(hs).query_pairs(18)
drop = {b for a, b in pairs}
hs = np.array([p for i, p in enumerate(hs) if i not in drop])
print("houses", len(hs))
v = np.zeros((H, W), np.uint8)
for x, y in hs:
    cv2.circle(v, (int(x / 10), int((DEEP - y) / 10)), 3, 1, -1)
q[(v > 0) & (q != 3) & (q != 2)] = 4
cv2.fillPoly(v, [P(t) for t in TOWNS], 2)
q[(v == 2) & (q != 3)] = 4


# covers, in blocks of 2 km
def blocks(name, arrays):
    z = [
        zlib.compress(
            a,
            9,
        )[2:-4]
        for a in arrays
    ]
    at = np.cumsum([0] + [len(b) for b in z])
    (OUT / name).write_bytes(np.array(at, "<u4").tobytes() + b"".join(z))
    print(name, round((OUT / name).stat().st_size / 1e6, 2), "MB", len(z), "blocks")


south = q[::-1]  # from the south
blocks(
    "covers.bin",
    [south[y : y + 200, x : x + 200].tobytes() for y in range(0, H, 200) for x in range(0, W, 200)],
)
over = south.reshape(H // 5, 5, W // 5, 5)
many = np.stack([(over == k).sum((1, 3)) for k in range(5)])
many[4] *= 3
(OUT / "overview.bin").write_bytes(zlib.compress(many.argmax(0).astype(np.uint8).tobytes(), 9)[2:-4])
print("overview", (OUT / "overview.bin").stat().st_size)
g = np.load("g/ground20.npy")[::-1]
g = np.pad(g, ((1, 1), (1, 1)), mode="edge")
node = (g[:-1, :-1] + g[1:, :-1] + g[:-1, 1:] + g[1:, 1:])[::2, ::2] / 4
node = np.round(node * 10).clip(-300, 3000).astype(np.int32)
print("nodes", node.shape)
plain = float(np.median(node[n0 // 40 : (n0 + 6000) // 40, e0 // 40 : (e0 + 7000) // 40])) / 10
print("Summa lies at", plain)


def hb(a):
    d = a.copy()
    d[:, 1:] = a[:, 1:] - a[:, :-1]
    d[1:, 0] = a[1:, 0] - a[:-1, 0]
    d[1:, 1:] -= d[:-1, 1:]
    d = d.astype("<i2")
    z = ((d << 1) ^ (d >> 15)).astype("<u2")
    return (z & 255).astype(np.uint8).tobytes() + (z >> 8).astype(np.uint8).tobytes()


blocks(
    "heights.bin", [hb(node[y : y + 50, x : x + 50]) for y in range(0, 2300, 50) for x in range(0, 3500, 50)]
)
front = json.load(open("g/front.json"))
(OUT / "bunkers.json").write_text(open("g/bunkers.json").read())
I = lambda l: [[int(round(a)), int(round(b))] for a, b in l]
(OUT / "lines.json").write_text(
    json.dumps(
        {"roads": roads, "railways": list(rails.values()), "rivers": rivers, "houses": I(hs)},
        separators=(",", ":"),
    )
)


def along(l, k):
    l = np.array(l, float)
    s = np.r_[0, np.cumsum(np.hypot(*np.diff(l, axis=0).T))]
    return [
        [int(np.interp(t, s, l[:, 0])), int(np.interp(t, s, l[:, 1]))]
        for t in (np.arange(k) + 0.5) / k * s[-1]
    ]


hand = {
    "summa": list(SUMMA),
    "summa_lies": round(plain),
    "names": [
        {"name": a, "at": [int(b * 1000), int(c * 1000)], "size": d, "kind": k}
        for k, l in (("Place", NAMES), ("Water", WATERS), ("Swamp", SWAMPS))
        for a, b, c, d in l
    ],
    "border": [[int(a * 1000), int(b * 1000)] for a, b in BORDER],
    "trenches": [
        {"name": k, "corners": v, "bunkers": BUNKERS.get(k, 0), "is_field": k in FURTHER_BACK}
        for k, v in front.items()
    ],
}
t = json.dumps(hand, ensure_ascii=False, indent=None)
(OUT / "isthmus.json").write_text(
    json.dumps(hand, ensure_ascii=False, separators=(",", ":"))
    .replace("},{", "},\n{")
    .replace('],"', '],\n"')
    .replace(":[{", ":[\n{")
    + "\n"
)
np.save("g/packed10.npy", q)
pal = np.array([[60, 110, 60], [225, 215, 170], [150, 140, 190], [230, 200, 150], [90, 90, 160]], np.uint8)[
    :, ::-1
]
pal[3] = (230, 200, 150)
im = pal[q].copy()
for l in roads:
    cv2.polylines(
        im, [np.array([(x / 10, (DEEP - y) / 10) for x, y in l], np.int32)], False, (40, 40, 200), 2
    )
for l in rails.values():
    cv2.polylines(im, [np.array([(x / 10, (DEEP - y) / 10) for x, y in l], np.int32)], False, (0, 0, 0), 3)
for l in rivers:
    cv2.polylines(im, [np.array([(x / 10, (DEEP - y) / 10) for x, y in l], np.int32)], False, (255, 80, 0), 2)
for l in front.values():
    cv2.polylines(
        im, [np.array([(x / 10, (DEEP - y) / 10) for x, y in l], np.int32)], False, (255, 0, 255), 4
    )
cv2.rectangle(
    im, (e0 // 10, (DEEP - n0 - 6000) // 10), ((e0 + 7000) // 10, (DEEP - n0) // 10), (0, 255, 255), 4
)
cv2.imwrite("packed.png", cv2.resize(im, (1750, 1150), interpolation=cv2.INTER_AREA))
cv2.imwrite("p_taipale.png", im[2300:3700, 11000:12600])
cv2.imwrite("p_summa.png", im[3500:4700, 3300:4900])
