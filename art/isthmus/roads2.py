import numpy as np, cv2, time
from grid import *
from hand import *
from skimage.morphology import skeletonize
from skimage.graph import MCP_Geometric
from scipy.ndimage import distance_transform_edt

t0 = time.time()
L = np.load("g/lines10.npz")
red, black = L["red"].copy(), L["black"]
H, W = red.shape
P = lambda pts: np.round([(e * 100, (92 - n) * 100) for e, n in pts]).astype(np.int32)
thick = cv2.morphologyEx(
    cv2.morphologyEx((red > 0).astype(np.uint8), cv2.MORPH_CLOSE, np.ones((7, 7), np.uint8)),
    cv2.MORPH_OPEN,
    np.ones((13, 13), np.uint8),
)
n, lab, st, _ = cv2.connectedComponentsWithStats(cv2.dilate(thick, np.ones((9, 9), np.uint8)))
big = np.maximum(st[:, 2], st[:, 3]) >= 150
big[0] = False
red[big[lab]] = 0
Y = lambda north: int((DEEP - north) / 10)
red[Y(80200) : Y(79400), :5800] = 0  # the frame of the Antrea sheet


def km(e0, n0, e1, n1):
    red[Y(n1) : Y(n0), int(e0 / 10) : int(e1 / 10)] = 0


wc = np.load("g/wc10.npy", mmap_mode="r")
s_ = slice(Y(14300), H)
red[s_, 5000:9200][cv2.erode((wc[s_, 5000:9200] == 80).astype(np.uint8), np.ones((9, 9), np.uint8)) > 0] = (
    0  # the border at sea
)
km(86500, 0, 92000, 12000)  # Systerbäck, behind the border
bl = np.zeros((H, W), np.uint8)
cv2.polylines(bl, [P(BORDER)], False, 1)
su = np.zeros((H, W), np.uint8)
cv2.fillPoly(su, [P(SOVIET)], 1)
d = distance_transform_edt(bl == 0)
red[(d < 25) | ((su > 0) & (d < 48))] = 0
m = (red >= 1).astype(np.uint8)
m = cv2.morphologyEx(m, cv2.MORPH_CLOSE, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (7, 7)))
n, lab, st, _ = cv2.connectedComponentsWithStats(m, connectivity=8)
keep = np.maximum(st[:, 2], st[:, 3]) >= 25
keep[0] = False
sk = skeletonize(keep[lab])
cost = np.where(red > 0, 1.0, np.where(black >= 2, 2.0, 14.0)).astype(np.float32)
cost[sk] = 0.3
K = np.ones((3, 3), np.uint8)


def ends(sk):
    c = cv2.filter2D(sk.astype(np.uint8), -1, K)
    return np.argwhere(sk & (c == 2))


R = 90
for rnd in range(3):
    n, lab = cv2.connectedComponents(sk.astype(np.uint8), connectivity=8)
    E = ends(sk)
    made = 0
    for y, x in E:
        y0, y1, x0, x1 = max(y - R, 0), min(y + R + 1, H), max(x - R, 0), min(x + R + 1, W)
        l = lab[y0:y1, x0:x1]
        other = (l > 0) & (l != lab[y, x])
        if not other.any():
            continue
        g = MCP_Geometric(cost[y0:y1, x0:x1])
        goal = np.argwhere(other)
        cu, _ = g.find_costs([(y - y0, x - x0)])
        v = cu[other]
        i = v.argmin()
        if v[i] > [130, 200, 260][rnd]:
            continue
        for a, b in g.traceback(goal[i]):
            sk[y0 + a, x0 + b] = True
        made += 1
    print("round", rnd, "parts", n, "ends", len(E), "joined", made, round(time.time() - t0))
    sk = skeletonize(cv2.dilate(sk.astype(np.uint8), K) > 0)
for pts in LINKS:
    q = P(pts)
    for (x0, y0), (x1, y1) in zip(q, q[1:]):
        a, b = max(min(y0, y1) - 80, 0), max(min(x0, x1) - 80, 0)
        c = cost[a : max(y0, y1) + 81, b : max(x0, x1) + 81]
        g = MCP_Geometric(c)
        g.find_costs([(y0 - a, x0 - b)], [(y1 - a, x1 - b)])
        for r, t in g.traceback((y1 - a, x1 - b)):
            sk[a + r, b + t] = True
n, lab, st, _ = cv2.connectedComponentsWithStats(sk.astype(np.uint8), connectivity=8)
ok = st[:, 4] >= 250
ok[0] = False
sk = ok[lab]
np.save("g/roads10.npy", sk)
print("km", sk.sum() / 100, "parts", ok.sum(), round(time.time() - t0))
v = cv2.dilate(sk.astype(np.uint8), np.ones((5, 5), np.uint8)) * 255
cv2.imwrite("sk.png", cv2.resize(v, (1750, 1150), interpolation=cv2.INTER_AREA) * 2)
