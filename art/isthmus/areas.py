"""What covers the ground, 10 m squares: 0 woods, 1 open, 2 swamp, 3 water."""

import numpy as np, cv2, time
from grid import *
from hand import SOVIET
from scipy.ndimage import distance_transform_edt

K = lambda r: cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (2 * r + 1, 2 * r + 1))
t0 = time.time()
H, W = DEEP // 10, WIDE // 10
F = 24.9546
k = np.load("g/mosaic.npz")["kind"][::2, ::2].copy()
wc = np.load("g/wc10.npy")
E_, N = np.meshgrid((np.arange(0, W + 20, 20) + 0.5) * 10, DEEP - (np.arange(0, H + 20, 20) + 0.5) * 10)
lon, lat = to_ll.transform(E_, N)
up = lambda a: cv2.warpAffine(
    a.astype(np.float32), np.float32([[20, 0, 0], [0, 20, 0]]), (W, H), flags=cv2.INTER_LINEAR
)
lo, la = up(lon - F), up(lat - 60)
near = np.zeros((H, W), bool)
for v in (3.5, 4.5, 5.5):
    near |= np.abs(lo - v) * 54800 < 220
near |= np.abs(la - 0.5) * 111400 < 220
near |= (np.abs(np.arange(W) * 10 - 61745) < 290)[None, :] & (
    DEEP - np.arange(H)[:, None] * 10 < 48000
)  # two sheets end short of each other here
bad = near.copy()
# the olive bands along the edges of the crown's forests are no fields
rgb = np.load("g/rgb5.npy", mmap_mode="r")
for a in range(0, H, 500):
    s = np.asarray(rgb[2 * a : 2 * a + 1000 : 2, ::2]).astype(np.int16)
    r, g, b = s[..., 0], s[..., 1], s[..., 2]
    o = ((r < 195) & (r > 90) & (np.abs(r - g) < 35) & (r - b > 35)).astype(np.uint8)
    o = cv2.dilate(cv2.morphologyEx(o, cv2.MORPH_OPEN, K(2)), K(6))
    bad[a : a + 500] |= (o > 0) & (k[a : a + 500] != 3)
su = np.zeros((H, W), np.uint8)
cv2.fillPoly(su, [np.round([(e * 100, (92 - n) * 100) for e, n in SOVIET]).astype(np.int32)], 1)
su = su > 0
out = ((k == 255) & ~near) | su
O = lambda m, r: cv2.morphologyEx(m.astype(np.uint8), cv2.MORPH_OPEN, K(r)) > 0
water = wc == 80
# only swamp that is not a strip along a shore
# and not the sea of a map that lies a little off
n_, lab, st, _ = cv2.connectedComponentsWithStats((k == 2).astype(np.uint8), connectivity=4)
wet = np.bincount(lab[water], minlength=n_) / st[:, 4]
wet[0] = 0
from_shore = distance_transform_edt(
    ~cv2.morphologyEx(water.astype(np.uint8), cv2.MORPH_OPEN, K(15)).astype(bool)
)
k[(wet[lab] > 0.5) & (from_shore < 50) & ~water] = 254
sw = (k == 2) & ~water
k[(k == 2) & ~O(sw, 4)] = 254
old = (k == 3) & ~water
keep = O(old, 8)
k[(k == 3) & ~keep] = 254  # lakes that are gone today
k[bad] = 254
i = distance_transform_edt(k >= 254, return_distances=False, return_indices=True)
q = k[i[0], i[1]]
m = np.full(256, 1, np.uint8)
m[10] = 0
m[90] = 2
m[80] = 3
q[out] = m[wc][out]
v = cv2.medianBlur(q, 31)
b_ = cv2.dilate(near.astype(np.uint8), K(8)) > 0
q = np.where(b_ & (q != 3), v, q)  # no bars where two sheets meet
thin = su & (q == 1)
q[thin & ~O(q == 1, 4)] = 0  # today's roads and power lines
q[water] = 3
q = cv2.medianBlur(q, 5)
q[O(water, 1)] = 3
np.save("g/areas10.npy", q)
u, c = np.unique(q, return_counts=True)
print(dict(zip(u.tolist(), (c / 1e4).round().tolist())), "km2", round(time.time() - t0))
pal = np.array([[60, 110, 60], [225, 215, 170], [150, 140, 190], [215, 190, 150]], np.uint8)[:, ::-1]
pal[3] = (230, 200, 150)
cv2.imwrite("areas.png", cv2.resize(pal[q], (1750, 1150), interpolation=cv2.INTER_AREA))


def crop(e, n, w, h, f):
    cv2.imwrite(
        f,
        cv2.resize(
            pal[q[(DEEP - n - h) // 10 : (DEEP - n) // 10, e // 10 : (e + w) // 10]],
            None,
            fx=1,
            fy=1,
            interpolation=cv2.INTER_AREA,
        ),
    )


crop(34000, 44000, 14000, 12000, "a_summa.png")
crop(108000, 54000, 16000, 14000, "a_taipale.png")
