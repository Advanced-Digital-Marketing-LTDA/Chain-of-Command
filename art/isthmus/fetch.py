import sys
import numpy as np, rasterio
from rasterio.warp import reproject, Resampling
from rasterio.transform import from_origin
from grid import *
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

which = sys.argv[1]
if which == "dem":
    out = np.full((DEEP // 20, WIDE // 20), 0, np.float32)
    t = from_origin(0, DEEP, 20, 20)
    acc = np.full_like(out, np.nan)
    for f in sorted(Path("dl/dem").glob("*.tif")):
        with rasterio.open(f) as r:
            part = np.full_like(out, np.nan)
            reproject(
                rasterio.band(r, 1),
                part,
                dst_transform=t,
                dst_crs=CRS_TM.to_wkt(),
                resampling=Resampling.bilinear,
                dst_nodata=np.nan,
            )
            acc = np.where(np.isnan(acc), part, acc)
    print(np.isnan(acc).mean(), np.nanmin(acc), np.nanmax(acc))
    np.save("g/dsm20.npy", acc)
else:
    t = from_origin(0, DEEP, 10, 10)

    def one(n):
        url = f"/vsicurl/https://esa-worldcover.s3.eu-central-1.amazonaws.com/v200/2021/map/ESA_WorldCover_10m_2021_v200_{n}_Map.tif"
        part = np.zeros((DEEP // 10, WIDE // 10), np.uint8)
        with rasterio.open(url) as r:
            reproject(
                rasterio.band(r, 1),
                part,
                dst_transform=t,
                dst_crs=CRS_TM.to_wkt(),
                resampling=Resampling.nearest,
                num_threads=2,
            )
        return part

    with ThreadPoolExecutor(2) as p:
        a, b = p.map(one, ["N60E027", "N60E030"])
    wc = np.where(a > 0, a, b)
    np.save("g/wc10.npy", wc)
    print(dict(zip(*np.unique(wc, return_counts=True))))
