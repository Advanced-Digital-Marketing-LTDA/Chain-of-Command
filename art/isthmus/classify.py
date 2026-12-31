"""What each pixel of an economic map shows, before it is laid over the ground."""

import sys, numpy as np, cv2
from PIL import Image

Image.MAX_IMAGE_PIXELS = None
SHEETS = {
    "II10": "LEHTI_II-10_Koivisto",
    "II11": "LEHTI_II_11_Kivennapa",
    "II12": "LEHTI_II-12_Metsapirtti",
    "III10": "LEHTI_III-10_Viipuri_40",
    "III11": "LEHTI_III_11-Raisala",
}
WOODS, OPEN, SWAMP, WATER = 0, 1, 2, 3


def box(a, n):
    return cv2.boxFilter(a.astype(np.uint8) * 100, -1, (n, n))


def run(key):
    rgb = np.asarray(Image.open(f"dl/econ/{SHEETS[key]}.tif").convert("RGB")).astype(np.int16)
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    lum = (r * 3 + g * 6 + b) // 10
    del rgb
    yellow = (r - b > 95) & (g > 140) & (r - g < 75) & (r > 170)
    dark = (b > r + 12) & (lum < 205) & (lum > 70)  # the band along a shore
    red = (r - g > 55) & (r - b > 40) & ~yellow
    ink = (lum < 115) & ~dark
    blue = (r - b < 28) & (lum > 115) & (lum < 232) & (g >= r - 2) & ~red
    hatch = box(blue | dark, 9)
    paper = ~(yellow | red | ink | dark | blue) & (lum > 195) & (r - b < 85)
    known = np.full(r.shape, 255, np.uint8)
    known[paper & (hatch < 12)] = WOODS
    known[(hatch > 33) & ~yellow & ~ink & ~red] = SWAMP
    known[yellow & (box(yellow, 5) > 30)] = OPEN
    band = box(dark, 7) > 40
    known[band] = WATER
    # Letters and lines take what is around them.
    del r, g, b, lum, hatch, blue, paper
    lost = (known == 255).astype(np.uint8)
    _, lab = cv2.distanceTransformWithLabels(lost, cv2.DIST_L2, 5, labelType=cv2.DIST_LABEL_PIXEL)
    near = np.zeros(lab.max() + 1, np.uint8)
    near[lab[lost == 0]] = known[lost == 0]
    full = near[lab]
    best = np.zeros(full.shape, np.uint8)
    out = np.zeros(full.shape, np.uint8)
    for k in range(4):
        share = cv2.boxFilter((full == k).astype(np.uint8) * 255, -1, (11, 11))
        more = share > best
        out[more] = k
        best[more] = share[more]
    full = out
    np.savez(f"g/{key}.npz", kind=full, dark=band, red=red, ink=ink)
    print(key, full.shape, np.bincount(full.ravel()) / full.size)


if __name__ == "__main__":
    run(sys.argv[1])
