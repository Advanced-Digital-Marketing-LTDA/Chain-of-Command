"""Downloads the heights and the land cover of every sheet."""

import math
import sys
from pathlib import Path

import numpy as np
import rasterio
from grid import SHEETS
from rasterio.transform import from_origin
from rasterio.warp import Resampling, reproject

DEM = "/vsicurl/https://copernicus-dem-30m.s3.amazonaws.com/Copernicus_DSM_COG_10_N{n:02}_00_E{e:03}_00_DEM/Copernicus_DSM_COG_10_N{n:02}_00_E{e:03}_00_DEM.tif"
COVER = "/vsicurl/https://esa-worldcover.s3.eu-central-1.amazonaws.com/v200/2021/map/ESA_WorldCover_10m_2021_v200_N{n:02}E{e:03}_Map.tif"


def read(sheet, url, step, metres, kind, how):
    south, west, north, east = sheet.box()
    shape = (sheet.deep // metres, sheet.wide // metres)
    to = from_origin(sheet.east, sheet.north + sheet.deep, metres, metres)
    out = np.full(shape, np.nan if kind == np.float32 else 0, kind)
    first = lambda v: math.floor(v / step) * step
    for n in range(first(south), math.ceil(north), step):
        for e in range(first(west), math.ceil(east), step):
            part = np.full_like(out, np.nan if kind == np.float32 else 0)
            try:
                with rasterio.open(url.format(n=n, e=e)) as tile:
                    reproject(rasterio.band(tile, 1), part, dst_transform=to, dst_crs=sheet.crs.to_wkt(),
                              resampling=how, dst_nodata=np.nan if kind == np.float32 else 0, num_threads=4)
            except rasterio.errors.RasterioIOError as error:
                # There is no tile where there is only sea. Any other error must not turn land into sea.
                if "404" not in str(error):
                    raise
                print("no tile", n, e, flush=True)
                continue
            is_new = np.isnan(out) if kind == np.float32 else out == 0
            out[is_new] = part[is_new]
    return out


if __name__ == "__main__":
    Path("g").mkdir(exist_ok=True)
    what, names = sys.argv[1], sys.argv[2:] or SHEETS
    for name in names:
        sheet = SHEETS[name]
        if what == "heights":
            np.save(f"g/{name}-dsm40.npy", read(sheet, DEM, 1, 40, np.float32, Resampling.average))
        elif what == "cover":
            np.save(f"g/{name}-cover20.npy", read(sheet, COVER, 3, 20, np.uint8, Resampling.mode))
        print("done", what, name, flush=True)
