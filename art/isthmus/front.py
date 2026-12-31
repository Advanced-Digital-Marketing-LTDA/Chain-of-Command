"""The lines of the front: a way over dry ground between points put in by hand."""

import json
import numpy as np, cv2
from grid import *
from hand import LINE, BEHIND, FURTHER_BACK, SUMMA
from skimage.graph import route_through_array
from scipy.ndimage import distance_transform_edt

q = np.load("g/areas10.npy")[::2, ::2]
g = np.load("g/ground20.npy")  # 20 m
water = q == 3
big = cv2.morphologyEx(water.astype(np.uint8), cv2.MORPH_OPEN, np.ones((15, 15), np.uint8)) > 0
d = distance_transform_edt(~big) * 20
cost = np.where(water, 60.0, np.where(q == 2, 5.0, 2.0))
cost = np.where((d > 30) & (d < 130) & ~water, 0.8, cost)
cost = np.where((d <= 30) & ~water, 4.0, cost)
cost[
    (DEEP - SUMMA[1] - 6060) // 20 : (DEEP - SUMMA[1] + 60) // 20,
    (SUMMA[0] - 60) // 20 : (SUMMA[0] + 7060) // 20,
] = 1e4  # Summa has its own trenches


def way(p):
    out = []
    for (e0, n0), (e1, n1) in zip(p, p[1:]):
        a = (int((92 - n0) * 50), int(e0 * 50))
        b = (int((92 - n1) * 50), int(e1 * 50))
        y, x = max(min(a[0], b[0]) - 60, 0), max(min(a[1], b[1]) - 60, 0)
        r, _ = route_through_array(
            cost[y : max(a[0], b[0]) + 61, x : max(a[1], b[1]) + 61],
            (a[0] - y, a[1] - x),
            (b[0] - y, b[1] - x),
            geometric=True,
        )
        out += [((c + x) * 20 + 10, DEEP - (r_ + y) * 20 - 10) for r_, c in r]
    out = [
        (c * 20 + 10, DEEP - r_ * 20 - 10)
        for r_, c in uncurl([((DEEP - y) // 20, x // 20) for x, y in out], 4, 60)
    ]
    s = cv2.approxPolyDP(np.array(out, np.int32)[:, None], 35, False)[:, 0]
    keep = [s[0]]
    for v in s[1:]:
        if np.hypot(*(v - keep[-1])) >= 60:
            keep.append(v)
    keep[-1] = s[-1]
    while True:  # no trench turns back on itself
        a = np.array(keep, float)
        i, o = a[1:-1] - a[:-2], a[2:] - a[1:-1]
        turn = np.degrees(np.arccos(np.clip((i * o).sum(1) / np.hypot(*i.T) / np.hypot(*o.T), -1, 1)))
        if len(turn) == 0 or turn.max() < 75:
            break
        del keep[int(turn.argmax()) + 1]
    wet = np.mean([water[min((DEEP - y) // 20, 4599), x // 20] for x, y in out])
    km = sum(np.hypot(*(np.subtract(b, a))) for a, b in zip(keep, keep[1:])) / 1000
    return [[int(x), int(y)] for x, y in keep], wet, km


out = {}
for k, v in {**LINE, **BEHIND, **FURTHER_BACK}.items():
    l, wet, km = way(v)
    out[k] = l
    print(k, len(l), "points", round(km, 1), "km, over water", round(float(wet), 2))
json.dump(out, open("g/front.json", "w"))
