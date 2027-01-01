"""Downloads what covers the land between the grounds, for the maps, and packs it into between.bin.

Each square has the cover of most of it. The rows run from south to north, as in the other files."""

import math
import sys
import zlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
import rasterio
from grid import ISTHMUS
from pyproj import Transformer
from rasterio.transform import from_origin
from rasterio.warp import Resampling, reproject
from scipy.ndimage import label

# In metres, as in crates/simulation/src/isthmus/between.rs.
PIXEL = 250
EAST, NORTH, WIDE, DEEP = -420_000, -160_000, 860_000, 1_400_000
# In square kilometres.
LARGEST_LAKE = 10_000
# The tiles of the land cover, in degrees.
TILE = 3
COVER = "/vsicurl/https://esa-worldcover.s3.eu-central-1.amazonaws.com/v200/2021/map/ESA_WorldCover_10m_2021_v200_N{n:02}E{e:03}_Map.tif"
WOODS, OPEN, SWAMP, WATER, SEA, ARCTIC = range(6)
CODES = {10: WOODS, 20: WOODS, 30: OPEN, 40: OPEN, 50: OPEN, 60: OPEN, 70: OPEN, 80: WATER, 90: SWAMP, 95: SWAMP, 100: OPEN}


def tile(corner):
    n, e = corner
    part = np.zeros((DEEP // PIXEL, WIDE // PIXEL), np.uint8)
    try:
        # The fourth overview has pixels of 160 m, which are enough here.
        with rasterio.open(COVER.format(n=n, e=e), overview_level=3) as its:
            to = from_origin(EAST, NORTH + DEEP, PIXEL, PIXEL)
            reproject(rasterio.band(its, 1), part, dst_transform=to, dst_crs=ISTHMUS.to_wkt(), resampling=Resampling.mode, dst_nodata=0)
    except rasterio.errors.RasterioIOError as error:
        # There is no tile where there is only sea.
        print("no tile", n, e, str(error)[:120], flush=True)
    return part


def with_seas(out):
    """Lake Ladoga freezes like a sea, as in the game. The sea that reaches the northern edge is the Arctic Ocean."""
    waters, _ = label(out == WATER)
    sizes = np.bincount(waters[waters > 0]) * (PIXEL / 1000) ** 2
    for number in np.flatnonzero(sizes > LARGEST_LAKE):
        here = waters == number
        out[here] = ARCTIC if here[0].any() else SEA
    return out


def main():
    to_ll = Transformer.from_crs(ISTHMUS, "EPSG:4326", always_xy=True)
    easts, norths = np.meshgrid(np.linspace(EAST, EAST + WIDE, 50), np.linspace(NORTH, NORTH + DEEP, 50))
    lon, lat = to_ll.transform(easts, norths)
    first = lambda v: math.floor(v / TILE) * TILE
    corners = [(n, e) for n in range(first(lat.min()), math.ceil(lat.max()), TILE) for e in range(first(lon.min()), math.ceil(lon.max()), TILE)]
    print(len(corners), "tiles", flush=True)
    found = np.zeros((DEEP // PIXEL, WIDE // PIXEL), np.uint8)
    with ThreadPoolExecutor(6) as pool:
        for part in pool.map(tile, corners):
            found = np.where(found == 0, part, found)
    out = np.full(found.shape, WATER, np.uint8)
    for code, cover in CODES.items():
        out[found == code] = cover
    out = with_seas(out)
    packer = zlib.compressobj(9, zlib.DEFLATED, -15)
    packed = packer.compress(out[::-1].tobytes()) + packer.flush()
    Path("between.bin").write_bytes(packed)
    np.save("between.npy", out)
    print(len(packed), "bytes", np.bincount(out.ravel()) / out.size)


if __name__ == "__main__":
    sys.exit(main())
