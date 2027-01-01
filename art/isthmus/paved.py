"""Finds the paved roads: those with the widest red on the army's maps. Their numbers go into lines.json."""

import json
import numpy as np, cv2
from pathlib import Path
from scipy.ndimage import map_coordinates, percentile_filter
from grid import DEEP, WIDE

FILE = Path(__file__).parents[2] / "crates/simulation/isthmus/lines.json"
# A road of the widest kind has this much red across it, in metres on the ground.
PAVED = 28
# The metres between two measurements along a road, and how many of them count for each place.
STEP, AROUND = 20, 201
lines = json.loads(FILE.read_text())
roads = [np.array(l, float) for l in lines["roads"]]
r, g, b = np.moveaxis(np.load("g/topo5.npy").astype(np.int16), 2, 0)
red = ((r - g > 45) & (r - b > 45) & (g < 150) & (r > 90)).astype(np.uint8)
blur = cv2.GaussianBlur(red.astype(np.float32), (0, 0), 2)
H, W = red.shape


def pixel(e, n):
    return ((DEEP - n) / 5).astype(int).clip(0, H - 1), (e / 5).astype(int).clip(0, W - 1)


def sample(l):
    """Places along a road, each with the direction across it."""
    far = np.r_[0, np.cumsum(np.hypot(*np.diff(l, axis=0).T))]
    t = np.arange(STEP / 2, far[-1], STEP)
    at = lambda t: np.c_[np.interp(t, far, l[:, 0]), np.interp(t, far, l[:, 1])]
    way = at(t + 10) - at(t - 10)
    way /= np.hypot(*way.T)[:, None] + 1e-9
    return at(t), np.c_[-way[:, 1], way[:, 0]]


samples = [sample(l) for l in roads]
# The maps lie a little beside the traced roads, not everywhere by as much.
T = 8000
all_places = np.concatenate([p for p, _ in samples])
beside = np.zeros((DEEP // T + 1, WIDE // T + 1, 2))
sure = np.zeros(beside.shape[:2])
easts, norths = np.arange(-60, 261, 15), np.arange(-180, 181, 15)
for a, b in np.ndindex(sure.shape):
    q = all_places[(abs(all_places - (b * T, a * T)) < T).all(1)]
    if len(q) < 60:
        continue
    v = np.array([[blur[pixel(q[:, 0] + e, q[:, 1] - n)].mean() for e in easts] for n in norths])
    i, j = np.unravel_index(v.argmax(), v.shape)
    beside[a, b] = easts[j], -norths[i]
    sure[a, b] = (v.max() - np.median(v)) * len(q) ** 0.5
smooth = lambda x: cv2.GaussianBlur(x, (0, 0), 0.7)
beside = np.dstack([smooth(beside[..., k] * sure) / np.maximum(smooth(sure), 1e-9) for k in (0, 1)])


def width(p, n):
    """How wide the line of red is that runs along with this road, at each of its places."""
    if len(p) == 0:
        return np.zeros(0)
    by = [map_coordinates(beside[..., k], p.T[::-1] / T, order=1, mode="nearest") for k in (0, 1)]
    p = p + np.stack(by, 1)
    off = np.arange(-90, 90.1, 5)
    q = p[:, None] + n[:, None] * off[None, :, None]
    v = blur[pixel(q[..., 0], q[..., 1])] - abs(off) / 90 * 0.15
    turn = abs(off[:, None] - off[None]) / 5 * 0.12
    best, back = v[0], []
    for here in v[1:]:
        m = best[None] - turn
        back.append(m.argmax(1))
        best = m.max(1) + here
    k = best.argmax()
    path = [k]
    for step in back[::-1]:
        k = step[k]
        path.append(k)
    p = p + n * off[path[::-1]][:, None]
    off = np.arange(-50, 50.1, 2.5)
    q = p[:, None] + n[:, None] * off[None, :, None]
    wide, middle = np.zeros(len(p)), len(off) // 2
    for i, across in enumerate(red[pixel(q[..., 0], q[..., 1])] > 0):
        there = np.flatnonzero(across)
        if len(there) == 0:
            continue
        c = there[abs(there - middle).argmin()]
        if abs(c - middle) > 6:
            continue
        gaps = np.flatnonzero(~across)
        left = gaps[gaps < c].max(initial=-1)
        right = gaps[gaps > c].min(initial=len(off))
        wide[i] = (right - left - 1) * 2.5
    return wide


widths = [width(p, n) for p, n in samples]
# A road goes on in the one that leads straight on where it ends.
ends = {}
for k, l in enumerate(roads):
    for side, (p, q) in enumerate([(l[0], l[min(4, len(l) - 1)]), (l[-1], l[-min(5, len(l))])]):
        way = (q - p) / (np.hypot(*(q - p)) + 1e-9)
        ends.setdefault(tuple((p / 40).round()), []).append((k, side, way))
goes_on = {}
for meet in ends.values():
    pairs = [(x[2] @ y[2], x[:2], y[:2]) for i, x in enumerate(meet) for y in meet[i + 1 :]]
    for straight, x, y in sorted(pairs, key=lambda it: it[0]):
        if straight < -0.7 and x not in goes_on and y not in goes_on:
            goes_on[x], goes_on[y] = y, x
paved, seen = [], set()
for k in range(len(roads)):
    if k in seen:
        continue
    side, passed = 0, {k}
    while (k, side) in goes_on and goes_on[k, side][0] not in passed:
        k, other = goes_on[k, side]
        passed.add(k)
        side = 1 - other
    chain = []
    while k not in seen:
        seen.add(k)
        chain.append((k, side))
        if (k, 1 - side) not in goes_on:
            break
        k, side = goes_on[k, 1 - side]
    whole = np.concatenate([widths[k][:: -1 if side else 1] for k, side in chain])
    if len(whole) == 0:
        continue
    size = min(AROUND, len(whole) * 2 - 1)
    whole = percentile_filter(whole, 55, size=size, mode="reflect")
    for k, _ in chain:
        its, whole = whole[: len(widths[k])], whole[len(widths[k]) :]
        if len(its) and np.median(its) >= PAVED:
            paved.append(k)
lines["paved"] = sorted(paved)
FILE.write_text(json.dumps(lines, separators=(",", ":")))
print(len(paved), "of", len(roads), "roads are paved")
