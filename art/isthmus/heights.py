"""The bare ground from the satellite's heights: woods taken off, water level."""

import numpy as np, cv2, time
from grid import *

t0 = time.time()
d = np.load("g/dsm20.npy")
wc = np.load("g/wc10.npy")
H, W = d.shape
box = lambda m: m.reshape(H, 2, W, 2).mean((1, 3)).astype(np.float32)
tree = box(wc == 10)
wat = box(wc == 80) > 0.5
G = lambda a, s: cv2.GaussianBlur(a.astype(np.float32), (0, 0), s / 20)


def far(a, s, k):  # a wide blur, made small first
    b = cv2.resize(a.astype(np.float32), (W // k, H // k), interpolation=cv2.INTER_AREA)
    return cv2.resize(cv2.GaussianBlur(b, (0, 0), s / 20 / k), (W, H), interpolation=cv2.INTER_LINEAR)


# How high the woods stand: 100 to 200 m inside them, against the nearest wide field, less the rise of the land itself.
from scipy.ndimage import distance_transform_edt

k = cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (13, 13))
O = lambda m: cv2.morphologyEx(m.astype(np.uint8), cv2.MORPH_OPEN, k) > 0
op = box((wc == 30) | (wc == 40))
field = O(op > 0.8)
full = O(tree > 0.8)
dist, i = distance_transform_edt(~field, return_indices=True)
dist *= 20
rim = full & (dist > 100) & (dist < 200)
diff = np.where(rim, d - d[i[0], i[1]] - 0.01 * dist, 0)
rim &= np.abs(diff) < 25
diff *= rim
whole = diff[rim].mean()
near = far(rim, 2500, 4)
c = (far(diff, 2500, 4) + 0.02 * whole) / (near + 0.02)
print(
    "canopy, m: regions",
    np.percentile(c[full], [1, 25, 50, 75, 99]).round(1),
    "edges",
    np.percentile(diff[rim], [5, 25, 50, 75, 95]).round(1),
    round(time.time() - t0),
)
g = d - np.clip(c, 0, 25) * G(tree, 15)
g = g.astype(np.float32)
g = np.where(np.abs(g - cv2.medianBlur(g, 5)) > 6, cv2.medianBlur(g, 5), g)
land = (~wat).astype(np.float32)
a = G(g * land, 30) / np.maximum(G(land, 30), 1e-3)
b = G(g * land, 60) / np.maximum(G(land, 60), 1e-3)
s = G(tree, 30)
g = (a * (1 - s) + b * s) * (land > 0)  # woods leave a rough trace, so they are smoothed more
n, lab, st, cen = cv2.connectedComponentsWithStats(wat.astype(np.uint8), connectivity=8)
sea = np.argmax(np.where(np.arange(n) > 0, st[:, 4], 0))
ladoga = np.unique(lab[1500:3000, -30:])
level = np.zeros((H, W), np.float32)
f = wat.astype(np.float32)
local = G(f * d, 300) / np.maximum(G(f, 300), 1e-4)
order = np.argsort(lab[wat], kind="stable")
ls = lab[wat][order]
v = d[wat][order]
cut = np.flatnonzero(np.diff(ls)) + 1
med = np.zeros(n, np.float32)
spread = np.zeros(n, np.float32)
for a, b in zip(np.r_[0, cut], np.r_[cut, len(ls)]):
    p = np.percentile(v[a:b], [10, 50, 90])
    med[ls[a]] = p[1]
    spread[ls[a]] = p[2] - p[0]
print(
    "sea", med[sea], spread[sea], "Ladoga", [(int(l), float(med[l]), int(st[l, 4])) for l in ladoga if l][:4]
)
level = np.where(spread[lab] < 2, med[lab], local)
level[lab == sea] = 0
g = np.where(wat, level, g)
# a shore is never lower than its water
dist, i = distance_transform_edt(~wat, return_indices=True)
by = (dist <= 4) & ~wat
lev = level[i[0], i[1]]
g = np.where(by, np.maximum(g, lev + 0.15 * dist), g)
np.save("g/ground20.npy", g.astype(np.float32))
print("range", g.min(), g.max(), round(time.time() - t0))


def at(e, n):
    return round(float(g[int((DEEP - n) / 20), int(e / 20)]), 1), round(
        float(d[int((DEEP - n) / 20), int(e / 20)]), 1
    )


for name, e, n, want in [
    ("Summajarvi", 40100, 51000, 33),
    ("Muolaanjarvi", 53000, 58500, 18),
    ("Yskjarvi", 65500, 52900, 18),
    ("Kirkkojarvi", 69000, 56200, 14),
    ("Punnusjarvi", 74100, 57500, 14),
    ("Vuoksi W", 86000, 69000, 10.7),
    ("Valkjarvi", 85000, 58400, 94),
    ("Kuolemajarvi", 34500, 35500, 13),
    ("Halolanjarvi", 48500, 27000, 29.4),
    ("Rieskjarvi", 52000, 23500, 20.5),
    ("Kaukjarvi", 41500, 41500, 14.3),
    ("Kanneljarvi", 61000, 35500, 27),
    ("Pahajarvi", 81000, 37400, 104),
    ("Suvanto", 100000, 71500, 7.4),
    ("Siesjarvi", 87000, 30500, 94),
]:
    print(name, at(e, n), "map says", want)
gy, gx = np.gradient(g, 20)
shade = np.clip(150 + (-gx + gy) * 700, 0, 255)
shade[wat] = 230
cv2.imwrite("ground.png", cv2.resize(shade.astype(np.uint8), (1750, 1150), interpolation=cv2.INTER_AREA))


def crop(e, n, w, h, f):
    cv2.imwrite(
        f,
        cv2.resize(
            shade[(DEEP - n - h) // 20 : (DEEP - n) // 20, e // 20 : (e + w) // 20].astype(np.uint8),
            None,
            fx=2,
            fy=2,
        ),
    )


crop(34000, 44000, 14000, 12000, "h_summa.png")
