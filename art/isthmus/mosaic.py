"""Lays the sheets over the ground: 5 m pixels for lines, 10 m for areas."""

import numpy as np, cv2
from PIL import Image
from grid import *
from classify import SHEETS

Image.MAX_IMAGE_PIXELS = None
F = 24.9546
BOX = {
    "II10": (3.5, 60.0, 4.5, 60.5),
    "II11": (4.5, 60.0, 5.5, 60.5),
    "II12": (5.5, 60.4, 5.79, 60.92),
    "III10": (3.5, 60.5, 4.5, 61.0),
    "III11": (4.5, 60.5, 5.5, 61.0),
}


def terms(x, y, o):
    x, y = np.asarray(x) / 5000 - 1, np.asarray(y) / 5000 - 1
    return np.stack([x**i * y**j for i in range(o + 1) for j in range(o + 1 - i)], -1)


def inverse(key, shape):
    z = np.load(f"g/geo_{key}.npz")
    C, o = z["C"], int(z["order"])
    gx, gy = np.meshgrid(np.linspace(0, shape[1], 80), np.linspace(0, shape[0], 40))
    en = terms(gx.ravel(), gy.ravel(), o) @ C
    t = lambda e, n: terms(np.asarray(e) / 14.0, np.asarray(n) / 9.2, 6)
    D = np.linalg.lstsq(t(en[:, 0], en[:, 1]), np.stack([gx.ravel(), gy.ravel()], -1), rcond=None)[0]
    print(
        key,
        "inverse off by px",
        np.abs(t(en[:, 0], en[:, 1]) @ D - np.stack([gx.ravel(), gy.ravel()], -1)).max().round(2),
    )
    return lambda e, n: t(e, n) @ D


P = 5
H, W = DEEP // P, WIDE // P
rgb = np.zeros((H, W, 3), np.uint8)
kind = np.full((H, W), 255, np.uint8)
red = np.zeros((H, W), np.uint8)
ink = np.zeros((H, W), np.uint8)
dark = np.zeros((H, W), np.uint8)
for key in ["II12", "III11", "II11", "III10", "II10"]:
    z = np.load(f"g/{key}.npz")
    k = z["kind"]
    inv = inverse(key, k.shape)
    im = np.asarray(Image.open(f"dl/econ/{SHEETS[key]}.tif").convert("RGB"))
    layers = [
        z["red"].astype(np.uint8) * 255,
        z["ink"].astype(np.uint8) * 255,
        z["dark"].astype(np.uint8) * 255,
    ]
    l0, b0, l1, b1 = BOX[key]
    for a in range(0, H, 1000):
        n = DEEP - (np.arange(a, min(a + 1000, H)) + 0.5) * P
        e = (np.arange(W) + 0.5) * P
        E_, N = np.meshgrid(e[::20], n[::20])
        lon, lat = to_ll.transform(E_, N)
        ins = ((lon - F > l0) & (lon - F < l1) & (lat > b0) & (lat < b1)).astype(np.uint8)
        if not ins.any():
            continue
        ins = cv2.resize(ins, (W, len(n)), interpolation=cv2.INTER_NEAREST) > 0
        q = inv(E_, N).astype(np.float32)
        # E_ and N lie at every 20th middle
        gx = np.arange(W, dtype=np.float32) / 20
        gy = np.arange(len(n), dtype=np.float32) / 20
        GX, GY = np.meshgrid(gx, gy)
        q = np.pad(q, ((0, 1), (0, 1), (0, 0)), mode="reflect", reflect_type="odd")
        mx = cv2.remap(q[..., 0], GX, GY, cv2.INTER_LINEAR)
        my = cv2.remap(q[..., 1], GX, GY, cv2.INTER_LINEAR)
        s = slice(a, a + len(n))
        inside = ins & (mx > 0) & (my > 0) & (mx < k.shape[1] - 1) & (my < k.shape[0] - 1)
        v = cv2.remap(k, mx, my, cv2.INTER_NEAREST)
        kind[s][inside] = v[inside]
        v = cv2.remap(im, mx, my, cv2.INTER_LINEAR)
        rgb[s][inside] = v[inside]
        for o, l in zip((red, ink, dark), layers):
            v = cv2.remap(l, mx, my, cv2.INTER_LINEAR)
            o[s][inside] = v[inside]
    del im, z, k, layers
np.savez("g/mosaic.npz", kind=kind, red=red, ink=ink, dark=dark)
np.save("g/rgb5.npy", rgb)
Image.fromarray(rgb[::16, ::16]).save("mosaic.png")
