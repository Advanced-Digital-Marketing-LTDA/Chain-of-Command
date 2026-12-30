import numpy as np, cv2
from pathlib import Path
from grid import *

rgb = np.zeros((DEEP // 5, WIDE // 5, 3), np.uint8)
for f in sorted(Path("g").glob("topo_*.npz")):
    z = np.load(f)
    a = z["rgb"]
    r, c = z["at"]
    s = rgb[r : r + a.shape[0], c : c + a.shape[1]]
    m = a.any(2) & ~s.any(2)
    s[m] = a[m]
np.save("g/topo5.npy", rgb)
wc = np.load("g/wc10.npy")
w = cv2.resize((wc == 80).astype(np.uint8), (WIDE // 40, DEEP // 40), interpolation=cv2.INTER_AREA)
im = cv2.resize(rgb, (WIDE // 40, DEEP // 40), interpolation=cv2.INTER_AREA)
w = (
    cv2.resize((wc == 80).astype(np.float32), (WIDE // 40, DEEP // 40), interpolation=cv2.INTER_AREA) > 0.5
).astype(np.uint8)
ed = w - cv2.erode(w, np.ones((3, 3), np.uint8))
im[ed > 0] = (255, 0, 255)
cv2.imwrite("topo.png", cv2.resize(im[..., ::-1], (1750, 1150), interpolation=cv2.INTER_AREA))


def cut(e, n, s, o):
    r0 = (DEEP - n - s) // 5
    im = np.array(rgb[r0 : r0 + s // 5, e // 5 : (e + s) // 5])
    q = (np.array(wc[(DEEP - n - s) // 10 : (DEEP - n) // 10, e // 10 : (e + s) // 10]) == 80).astype(
        np.uint8
    )
    q = cv2.resize(q, (im.shape[1], im.shape[0]), interpolation=cv2.INTER_NEAREST)
    d = q - cv2.erode(q, np.ones((3, 3), np.uint8))
    im[d > 0] = (255, 0, 255)
    cv2.imwrite(o, cv2.resize(im[..., ::-1], (1200, 1200), interpolation=cv2.INTER_AREA))


cut(34000, 48000, 9000, "t1.png")
cut(108000, 56000, 9000, "t2.png")
cut(112000, 63000, 6000, "t3.png")
