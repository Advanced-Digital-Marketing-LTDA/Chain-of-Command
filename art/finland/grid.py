"""The grounds beyond the Isthmus. All of them are in metres east and north of the same point as the Isthmus."""

from dataclasses import dataclass

from pyproj import CRS, Transformer


def crs(lon, x, y):
    return CRS.from_proj4(f"+proj=tmerc +lat_0=60.05 +lon_0={lon} +k=1 +x_0={x} +y_0={y} +ellps=WGS84 +units=m")


# Those of download.openstreetmap.fr that hold the sheets.
EXTRACTS = ["finland", "karelia_republic", "murmansk_oblast", "leningrad_oblast"]
ISTHMUS = crs(29.6, 70_000, 0)


@dataclass
class Sheet:
    """A rectangle of ground, in whole squares of 2 km."""

    name: str
    east: int
    north: int
    wide: int
    deep: int
    crs: CRS = ISTHMUS

    def to_ll(self):
        return Transformer.from_crs(self.crs, "EPSG:4326", always_xy=True)

    def to_xy(self):
        return Transformer.from_crs("EPSG:4326", self.crs, always_xy=True)

    def box(self):
        """South, west, north and east, in degrees."""
        along = [i / 20 for i in range(21)]
        e = [self.east + a * self.wide for a in along]
        n = [self.north + a * self.deep for a in along]
        edge = [(x, y) for x in e for y in (n[0], n[-1])] + [(x, y) for x in (e[0], e[-1]) for y in n]
        lon, lat = self.to_ll().transform(*zip(*edge))
        return min(lat), min(lon), max(lat), max(lon)


def centred(name, south, west, north, east):
    """A sheet around these degrees, with a meridian of its own. Its middle is where it is on the map of the Isthmus."""
    lon, lat = (west + east) / 2, (south + north) / 2
    x, y = Transformer.from_crs("EPSG:4326", ISTHMUS, always_xy=True).transform(lon, lat)
    _, own = Transformer.from_crs("EPSG:4326", crs(lon, 0, 0), always_xy=True).transform(lon, lat)
    its = crs(lon, round(x), round(y - own))
    corners = Transformer.from_crs("EPSG:4326", its, always_xy=True).transform(
        [west, east, west, east], [south, south, north, north]
    )
    down = lambda v: int(v // 2000 * 2000)
    up = lambda v: int(-(-v // 2000) * 2000)
    e0, n0 = down(min(corners[0])), down(min(corners[1]))
    return Sheet(name, e0, n0, up(max(corners[0])) - e0, up(max(corners[1])) - n0, its)


SHEETS = {
    it.name: it
    for it in [
        Sheet("south", -200_000, 0, 200_000, 104_000),
        Sheet("north-of-the-isthmus", 0, 92_000, 140_000, 12_000),
        centred("ladoga", 61.28, 30.45, 62.85, 33.05),
        centred("kainuu", 63.90, 28.40, 65.30, 30.70),
        centred("salla", 66.45, 27.20, 67.35, 29.95),
        centred("petsamo", 68.85, 28.60, 69.85, 32.20),
    ]
}

if __name__ == "__main__":
    for it in SHEETS.values():
        print(it.name, it.east, it.north, it.wide, it.deep, [round(v, 2) for v in it.box()], it.wide * it.deep / 1e6, "km2")
