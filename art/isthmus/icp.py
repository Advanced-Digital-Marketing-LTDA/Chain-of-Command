import sys

sys.argv = ["x", "II12", "0.4"]
src = open(__file__.replace("icp.py", "georef.py")).read().rsplit("fit(sys.argv[1])", 1)[0]
exec(src.replace("(120,500,400),(40,300,250),(25,250,200)", ""))
L, T, R, B, l0, t0, l1, b0 = S["II12"]
z = np.load("g/II12.npz")["dark"]
z = cv2.morphologyEx(z.astype(np.uint8), cv2.MORPH_OPEN, np.ones((3, 3), np.uint8))
y, x = np.nonzero(z)
k = (y < 9200) & (x > 550) & (x < 3350)
x, y = x[k], y[k]
edge = cv2.subtract(
    water, cv2.erode(water, np.ones((3, 3), np.uint8), iterations=1)
)  # the first 10 m of water
d, lab = cv2.distanceTransformWithLabels(1 - edge, cv2.DIST_L2, 5, labelType=cv2.DIST_LABEL_PIXEL)
ey, ex = np.nonzero(edge)
order = lab[ey, ex]
ty = np.zeros(lab.max() + 1)
tx = ty.copy()
ty[order] = ey
tx[order] = ex


def affine(p, q, rigid):
    if not rigid:
        return np.linalg.lstsq(np.c_[p, np.ones(len(p))], q, rcond=None)[0]
    pc, qc = p - p.mean(0), q - q.mean(0)
    u, _, v = np.linalg.svd(pc.T @ (qc * [1, 1]))
    D = np.diag([1, np.sign(np.linalg.det(u @ v))])
    R_ = u @ D @ v
    k = 6.37
    M = k * R_
    return np.vstack([M, q.mean(0) - p.mean(0) @ M])


P = np.stack([x, -y], -1).astype(float)
cs = np.array([(L, -T), (R, -T), (L, -B), (R, -B)], float)
en = np.array([to_xy.transform(F + a, b) for a, b in [(l0, t0), (l1, t0), (l0, b0), (l1, b0)]])
print("corner lines", affine(cs, en, False))
best = None
for ox in range(-900, 901, 300):
    for oy in range(-900, 901, 300):
        M = affine(cs, en, True)
        M[2] += [ox, oy]
        sub = np.arange(0, len(P), 7)
        for i in range(40):
            p = P[sub] @ M[:2] + M[2]
            c = np.clip((p[:, 0] / 10).astype(int), 0, WIDE // 10 - 1)
            r = np.clip(((DEEP - p[:, 1]) / 10).astype(int), 0, DEEP // 10 - 1)
            l = lab[r, c]
            q = np.stack([tx[l] * 10 + 5, DEEP - (ty[l] * 10 + 5)], -1)
            e = np.hypot(*(p - q).T)
            k = e < max(60, 900 * 0.85**i)
            if k.sum() < 50:
                break
            M = affine(P[sub][k], q[k], i < 30)
        good = (e < 60).mean()
        if best is None or good > best[0]:
            best = (good, M, ox, oy)
            print(ox, oy, round(good, 2), M.round(3).tolist())
M = best[1]
g = np.array([(5000, 5000), (0, 0), (8000, 0), (0, 8000), (4000, 9000)], float)
C = np.linalg.lstsq(terms(g[:, 0], g[:, 1], 1), np.stack([g[:, 0], -g[:, 1]], -1) @ M[:2] + M[2], rcond=None)[
    0
]
np.savez("g/geo_II12.npz", C=C, order=1)
