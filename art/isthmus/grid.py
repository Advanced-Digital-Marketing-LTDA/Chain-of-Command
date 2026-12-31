"""The grid of the game's Isthmus: metres east and north of its south-western corner."""

import numpy as np
from pyproj import CRS, Transformer

CRS_TM = CRS.from_proj4("+proj=tmerc +lat_0=60.05 +lon_0=29.6 +k=1 +x_0=70000 +y_0=0 +ellps=WGS84 +units=m")
WIDE, DEEP = 140_000, 92_000
to_ll = Transformer.from_crs(CRS_TM, "EPSG:4326", always_xy=True)
to_xy = Transformer.from_crs("EPSG:4326", CRS_TM, always_xy=True)


def uncurl(line, near, ahead):
    """Cuts out where a line goes to a point and back the same way."""
    out = []
    i = 0
    a = np.array(line, float)
    while i < len(a):
        out.append(line[i])
        d = np.hypot(*(a[i + 1 : i + 1 + ahead] - a[i]).T)
        k = np.arange(1, len(d) + 1)
        back = np.flatnonzero((d <= near) & (k > 3 * near))
        i += int(k[back[-1]]) if len(back) else 1
    return out


if __name__ == "__main__":
    for n, lon, lat in [
        ("Viipuri", 28.735, 60.713),
        ("Koivisto", 28.61, 60.36),
        ("Rajajoki", 29.98, 60.13),
        ("Taipale", 30.72, 60.60),
        ("Summa", 28.85, 60.54),
    ]:
        print(n, [round(v) for v in to_xy.transform(lon, lat)])
    print(to_ll.transform(0, 0), to_ll.transform(WIDE, DEEP))
