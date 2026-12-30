import numpy as np, cv2, time
from grid import *
from skimage.morphology import skeletonize

t0 = time.time()
rgb = np.load("g/topo5.npy", mmap_mode="r")
H, W = rgb.shape[:2]
red = np.zeros((H // 2, W // 2), np.uint8)
black = np.zeros((H // 2, W // 2), np.uint8)
for a in range(0, H, 1000):
    s = np.asarray(rgb[a : a + 1000]).astype(np.int16)
    r, g, b = s[..., 0], s[..., 1], s[..., 2]
    m = ((r - g > 70) & (r - b > 70) & (r > 120) & (g < 135)).astype(np.uint8)
    k = ((s.max(2) < 120) & (s.max(2) > 0)).astype(np.uint8)
    red[a // 2 : (a + 1000) // 2] = m.reshape(m.shape[0] // 2, 2, W // 2, 2).sum((1, 3))
    black[a // 2 : (a + 1000) // 2] = k.reshape(k.shape[0] // 2, 2, W // 2, 2).sum((1, 3))
# from the map to the truth: 160 m to the west and 35 m to the north
M = np.float32([[1, 0, -16], [0, 1, -3.5]])
red = cv2.warpAffine(red, M, (W // 2, H // 2), flags=cv2.INTER_NEAREST)
black = cv2.warpAffine(black, M, (W // 2, H // 2), flags=cv2.INTER_NEAREST)
np.savez("g/lines10.npz", red=red, black=black)
m = (red >= 1).astype(np.uint8)
m = cv2.morphologyEx(m, cv2.MORPH_CLOSE, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (7, 7)))
n, lab, st, _ = cv2.connectedComponentsWithStats(m, connectivity=8)
big = np.maximum(st[:, 2], st[:, 3]) >= 40
big[0] = False
m = big[lab].astype(np.uint8)
print("parts", n, big.sum(), time.time() - t0)
sk = skeletonize(m > 0)
print("skeleton km", sk.sum() / 100, time.time() - t0)
np.save("g/skel.npy", sk)
v = cv2.dilate(sk.astype(np.uint8), np.ones((5, 5), np.uint8)) * 255
cv2.imwrite("sk.png", cv2.resize(v, (1750, 1150), interpolation=cv2.INTER_AREA) * 2)
