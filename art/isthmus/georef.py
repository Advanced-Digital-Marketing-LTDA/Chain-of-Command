"""Lays an economic map over the ground, by its shores and those of today."""

import sys
import numpy as np, cv2
from grid import *

F = 24.9546  # Helsinki observatory's meridian
# Rough corners of the neat line, as pixels: left, top, right, bottom, and the degrees there.
S = {
    "II10": (33 * 17.65, 70 * 17.65, 532 * 17.65, 574 * 17.65, 3.5, 60.5, 4.5, 60.0),
    "II11": (
        (663 - 640) * 16.64,
        (702 - 640) * 16.64,
        (1187 - 640) * 16.64,
        (1225 - 640) * 16.64,
        4.5,
        60.5,
        5.5,
        60.0,
    ),
    "II12": ((683 - 640) * 16.95, 265 * 16.95, (830 - 640) * 16.95, 522 * 16.95, 5.5, 60.75, 5.79, 60.5),
    "III10": ((1313 - 1280) * 16.85, 54 * 16.85, (1820 - 1280) * 16.85, 581 * 16.85, 3.5, 61.0, 4.5, 60.5),
    "III11": (33 * 17.0, (702 - 640) * 17.0, 535 * 17.0, (1217 - 640) * 17.0, 4.5, 61.0, 5.5, 60.5),
}


def terms(x, y, o):
    x, y = np.asarray(x) / 5000 - 1, np.asarray(y) / 5000 - 1
    return np.stack([x**i * y**j for i in range(o + 1) for j in range(o + 1 - i)], -1)


wc = np.load("g/wc10.npy")
water = (wc == 80).astype(np.uint8)
shore = cv2.subtract(water, cv2.erode(water, np.ones((3, 3), np.uint8), iterations=4))  # 40 m


def lay_over(key, low):
    L, T, R, B, l0, t0, l1, b0 = S[key]
    z = np.load(f"g/{key}.npz")
    dark = z["dark"].astype(np.uint8)
    dark = cv2.subtract(dark, cv2.erode(dark, np.ones((3, 3), np.uint8), iterations=8))
    H, W = dark.shape
    px = np.array([(L, T), (R, T), (L, B), (R, B)])
    en = np.array([to_xy.transform(F + a, b) for a, b in [(l0, t0), (l1, t0), (l0, b0), (l1, b0)]])
    C = np.linalg.lstsq(terms(px[:, 0], px[:, 1], 1), en, rcond=None)[0]
    order = 1
    half = 8  # work at 1/2 scale
    d2 = cv2.resize(dark * 255, (W // 2, H // 2), interpolation=cv2.INTER_AREA).astype(np.float32)
    for search, win, step in [
        (400, 900, 350 if low < 4 else 700),
        (120, 500, 400),
        (40, 300, 250),
        (25, 250, 200),
    ]:
        pts = []
        to = []
        sc = []
        yy, xx = np.mgrid[0 : H // 2, 0 : W // 2]
        tx = np.arange(W // 2) * 2 + 0.5
        ty = np.arange(H // 2) * 2 + 0.5
        e = np.empty((H // 2, W // 2), np.float32)
        n = np.empty_like(e)
        for a in range(0, H // 2, 500):
            t = (
                terms(
                    tx[None, :].repeat(len(ty[a : a + 500]), 0),
                    ty[a : a + 500, None].repeat(len(tx), 1),
                    order,
                )
                @ C
            )
            e[a : a + 500] = t[..., 0]
            n[a : a + 500] = t[..., 1]
        s2 = cv2.remap(
            shore * 255, e / 10 - 0.5, (DEEP - n) / 10 - 0.5, cv2.INTER_LINEAR, borderValue=0
        ).astype(np.float32)
        for y in range(win // 2 + search, H // 2 - win // 2 - search, step):
            for x in range(win // 2 + search, W // 2 - win // 2 - search, step):
                # where the modern shore of this window lies on the sheet
                q = s2[y - win // 2 : y + win // 2, x - win // 2 : x + win // 2]
                if q.mean() < low:
                    continue
                a = d2[
                    y - win // 2 - search : y + win // 2 + search,
                    x - win // 2 - search : x + win // 2 + search,
                ]
                if a.mean() < low / 4:
                    continue
                m = cv2.matchTemplate(
                    cv2.GaussianBlur(a, (0, 0), 2), cv2.GaussianBlur(q, (0, 0), 2), cv2.TM_CCOEFF_NORMED
                )
                _, v, _, (mx, my) = cv2.minMaxLoc(m)
                dx, dy = mx - search, my - search
                if v > 0.3:
                    pts.append((2 * (x + dx), 2 * (y + dy)))
                    to.append((e[y, x], n[y, x]))
                    sc.append(v)
        print(key, search, len(pts), "windows", np.round(sc, 2)[:12])
        pts, to = np.array(pts, float), np.array(to, float)
        keep = np.ones(len(pts), bool)
        order = 1 if search > 100 or key == "II12" else 3 if search < 30 else 2
        for _ in range(15):
            C = np.linalg.lstsq(terms(pts[keep, 0], pts[keep, 1], order), to[keep], rcond=None)[0]
            err = np.hypot(*(terms(pts[:, 0], pts[:, 1], order) @ C - to).T)
            keep = err < max(2.5 * np.median(err[keep]), 25)
        print(
            key,
            search,
            len(pts),
            keep.sum(),
            "median off by",
            round(float(np.median(err[keep]))),
            "m, 90%",
            round(float(np.percentile(err[keep], 90))),
        )
    a = terms([5000, 6000, 5000], [5000, 5000, 6000], order) @ C
    print(key, "metres for 1000 pixels", a[1] - a[0], a[2] - a[0])
    np.savez(f"g/geo_{key}.npz", C=C, order=order)


if __name__ == "__main__":
    # The sheet of Kivennapa has little shore.
    lay_over(sys.argv[1], 1 if sys.argv[1] == "II11" else 4)
