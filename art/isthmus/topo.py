"""Lays the army's 1:100 000 sheets over the ground by their 2 km grid, and keeps their roads."""

import sys
import numpy as np, cv2
from PIL import Image
from pyproj import Transformer, CRS
from grid import *

Image.MAX_IMAGE_PIXELS = None
GK = CRS.from_proj4(
    "+proj=tmerc +lat_0=0 +lon_0=30 +k=1 +x_0=500000 +y_0=0 +ellps=intl +towgs84=-96.062,-82.428,-121.753,4.801,0.345,-1.376,1.496 +units=m"
)
gk2xy = Transformer.from_crs(GK, CRS_TM, always_xy=True)
# file: west, east, south, north in km, and the rough corners of the grid in a picture 478 x 488 at most
S = {
    "4012_SEIVASTO": (420, 460, 6650, 6680),
    "4014_TERIJOKI": (460, 500, 6650, 6680),
    "4021_KOIVISTO": (410, 460, 6680, 6710),
    "4022_VIIPURI": (414, 460, 6710, 6740),
    "4023_KIVENNAPA": (460, 500, 6680, 6710),
    "4024_POLLAKKALA": (460, 500, 6710, 6740),
    "4041_RAASULI": (500, 540, 6680, 6710),
    "4042_RAUTU": (500, 540, 6710, 6740),
    "4111_ANTREA": (420, 460, 6740, 6770),
    "4113_RAISALA": (460, 500, 6740, 6770),
    "4131_PYHAJARVI": (500, 540, 6740, 6770),
}
# Sheets on which the frame looks like one more line of the grid: how many rows it is off by.
ROWS = {"4022_VIIPURI": -1, "4023_KIVENNAPA": 1, "4014_TERIJOKI": 1}
# The same for columns.
COLS = {"4041_RAASULI": -1}


def grid_of(key):
    w, e, s, n = S[key]
    im = np.asarray(Image.open(f"dl/maps/{key}.tif").convert("RGB"))
    lum = im.max(2)
    black = (lum < 125).astype(np.uint8)
    H, W = black.shape
    pitch = 2000 / 6.35
    # the grid is where long straight lines are
    hor = cv2.morphologyEx(black, cv2.MORPH_OPEN, np.ones((1, 61), np.uint8))
    ver = cv2.morphologyEx(black, cv2.MORPH_OPEN, np.ones((61, 1), np.uint8))

    def comb(line, count, axis):
        p = line.sum(axis).astype(float)
        p = np.convolve(p, np.ones(7), "same")
        best = (0, 0, 0)
        for k in np.arange(0.985, 1.0151, 0.0025):
            off = np.arange(count + 1) * pitch * k
            hi = int(len(p) - off[-1] - 1)
            if hi <= 0:
                continue
            idx = (np.arange(hi)[:, None] + off[None, :]).astype(int)
            v = np.sqrt(p[idx]).sum(1)
            a = v.argmax()
            if v[a] > best[0]:
                best = (v[a], a, k)
        return best

    _, y0, ky = comb(hor[: int(H * 0.8)], (n - s) // 2, 1)
    _, x0, kx = comb(ver[: int(H * 0.75)], (e - w) // 2, 0)
    y0 += ROWS.get(key, 0) * pitch * ky
    x0 += COLS.get(key, 0) * pitch * kx
    cross = lambda r: np.maximum(cv2.getStructuringElement(cv2.MORPH_CROSS, (2 * r + 1, 2 * r + 1)), 0)
    # each crossing
    px = []
    en = []
    t = np.zeros((81, 81), np.float32)
    t[39:42, :] = 1
    t[:, 39:42] = 1
    t -= t.mean()
    bl = black.astype(np.float32)
    A = None
    for rnd, R in ((0, 60), (1, 30)):
        px = []
        en = []
        for i in range((e - w) // 2 + 1):
            for j in range((n - s) // 2 + 1):
                gx, gy = w + 2 * i, n - 2 * j
                x, y = (
                    (x0 + i * pitch * kx, y0 + j * pitch * ky)
                    if A is None
                    else np.array([1, gx - w, gy - s, (gx - w) * (gy - s)]) @ A
                )
                x, y = int(round(x)), int(round(y))
                r = R + 40
                if x - r < 0 or y - r < 0 or x + r >= W or y + r >= H:
                    continue
                m = cv2.matchTemplate(bl[y - r : y + r + 1, x - r : x + r + 1], t, cv2.TM_CCOEFF_NORMED)
                _, v, _, (a, b) = cv2.minMaxLoc(m)
                if v > 0.45:
                    px.append((x - r + a + 40, y - r + b + 40))
                    en.append((gx - w, gy - s))
        P = np.array(px, float)
        G = np.array(en, float)
        B = np.c_[np.ones(len(G)), G, G[:, 0] * G[:, 1]]
        keep = np.ones(len(G), bool)
        for _ in range(15):
            A = np.linalg.lstsq(B[keep], P[keep], rcond=None)[0]
            err = np.hypot(*(B @ A - P).T)
            keep = err < max(3 * np.median(err[keep]), 3)
    print(
        key,
        "crossings",
        len(G),
        keep.sum(),
        "off by px",
        np.median(err[keep]).round(1),
        "px per km",
        (A[1][0]).round(2),
        (-A[2][1]).round(2),
        flush=True,
    )
    return im, A


P = 5
H, W = DEEP // P, WIDE // P
if __name__ == "__main__":
    key = sys.argv[1]
    im, A = grid_of(key)
    w, e, s, n = S[key]
    xs = [gk2xy.transform(a * 1000, b * 1000) for a in (w, e) for b in (s, n)]
    c0 = max(int(min(x for x, _ in xs) / P) - 2, 0)
    c1 = min(int(max(x for x, _ in xs) / P) + 2, W)
    r0 = max(int((DEEP - max(y for _, y in xs)) / P) - 2, 0)
    r1 = min(int((DEEP - min(y for _, y in xs)) / P) + 2, H)
    E, N = np.meshgrid((np.arange(c0, c1 + 40, 20) + 0.5) * P, DEEP - (np.arange(r0, r1 + 40, 20) + 0.5) * P)
    a, b = gk2xy.transform(E, N, direction="INVERSE")
    a = a / 1000
    b = b / 1000
    q = (np.stack([np.ones_like(a), a - w, b - s, (a - w) * (b - s)], -1) @ A).astype(np.float32)
    GX, GY = np.meshgrid(np.arange(c1 - c0, dtype=np.float32) / 20, np.arange(r1 - r0, dtype=np.float32) / 20)
    f = lambda v: cv2.remap(v.astype(np.float32), GX, GY, cv2.INTER_LINEAR)
    out = cv2.remap(im, f(q[..., 0]), f(q[..., 1]), cv2.INTER_LINEAR)
    a, b = f(a), f(b)
    out[~((a >= w) & (a < e) & (b >= s) & (b < n))] = 0
    np.savez(f"g/topo_{key}.npz", rgb=out, at=(r0, c0))
