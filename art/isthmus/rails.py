"""The railways: the thick black lines between points put in by hand."""

import json
import numpy as np, cv2
from grid import *
from hand import RAILS
from skimage.graph import route_through_array

rgb = np.load("g/topo5.npy", mmap_mode="r")
H, W = DEEP // 10, WIDE // 10
th = np.zeros((H, W), np.uint8)
for a in range(0, rgb.shape[0], 1000):
    lo, hi = max(a - 10, 0), min(a + 1010, rgb.shape[0])
    s = np.asarray(rgb[lo:hi])
    b = ((s.max(2) < 105) & (s.max(2) > 0)).astype(np.uint8)
    b = cv2.morphologyEx(b, cv2.MORPH_OPEN, np.ones((6, 6), np.uint8))[
        a - lo : a - lo + min(1000, rgb.shape[0] - a)
    ]
    th[a // 2 : a // 2 + b.shape[0] // 2] = b.reshape(b.shape[0] // 2, 2, W, 2).max((1, 3))
th = cv2.warpAffine(th, np.float32([[1, 0, -16], [0, 1, -3.5]]), (W, H), flags=cv2.INTER_NEAREST)
cost = np.where(th > 0, 1.0, 9.0).astype(np.float32)
out = {}
for name, p in RAILS.items():
    q = []
    for (e0, n0), (e1, n1) in zip(p, p[1:]):
        a = (int((92 - n0) * 100), int(e0 * 100))
        b = (int((92 - n1) * 100), int(e1 * 100))
        q.append((a, b))

    # snap each point to thick black within 400 m
    def snap(y, x):
        s = th[y - 40 : y + 41, x - 40 : x + 41]
        i = np.argwhere(s)
        if len(i) == 0:
            return y, x
        j = np.hypot(*(i - 40).T).argmin()
        return y - 40 + int(i[j][0]), x - 40 + int(i[j][1])

    pts = [snap(*q[0][0])] + [snap(*b) for _, b in q]
    line = []
    miss = []
    for a, b in zip(pts, pts[1:]):
        y0, x0 = max(min(a[0], b[0]) - 120, 0), max(min(a[1], b[1]) - 120, 0)
        y1, x1 = max(a[0], b[0]) + 121, max(a[1], b[1]) + 121
        r, _ = route_through_array(
            cost[y0:y1, x0:x1], (a[0] - y0, a[1] - x0), (b[0] - y0, b[1] - x0), geometric=True
        )
        r = np.array(r) + (y0, x0)
        miss.append(round(float((th[r[:, 0], r[:, 1]] == 0).mean()), 2))
        line += r.tolist()
    line = uncurl(line, 6, 150)
    out[name] = [(x * 10 + 5, DEEP - y * 10 - 5) for y, x in line]
    print(name, round(len(line) / 100, 1), "km; share off the black, by piece", miss)
json.dump(out, open("g/rails.json", "w"))
