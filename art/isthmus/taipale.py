import numpy as np, cv2
from grid import *

rgb = np.load("g/topo5.npy", mmap_mode="r")


def cover(e, n, w, h):
    x0 = (e + 160) // 5
    y0 = (DEEP - (n + h - 35)) // 5
    s = np.asarray(rgb[y0 : y0 + h // 5, x0 : x0 + w // 5]).astype(np.int16)
    r, g, b = s[..., 0], s[..., 1], s[..., 2]
    wh = ((r > 225) & (b > 195) & (r - b < 60)).astype(np.float32)
    ye = ((r > 200) & (r - b > 75) & (g > 170)).astype(np.float32)
    hatch = (s.max(2) < 150).astype(np.float32)
    B = lambda a: cv2.GaussianBlur(a, (0, 0), 6)
    f = B(wh) / np.maximum(B(wh) + B(ye), 1e-3)
    return cv2.resize((f > 0.5).astype(np.uint8), (w // 10, h // 10), interpolation=cv2.INTER_NEAREST)


if __name__ == "__main__":
    a = cover(108000, 52000, 16000, 18000)
    print(a.mean())
    cv2.imwrite("tp.png", a[::1, ::1] * 200)
