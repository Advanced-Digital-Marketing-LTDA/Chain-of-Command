# The scripts that made the rest of the ground

They turn the sources named in [the ground of the Isthmus](../../docs/isthmus.md#sources) into the files of the other sheets in `crates/simulation/isthmus`: `south`, `north-of-the-isthmus`, `ladoga`, `kainuu`, `salla` and `petsamo`. `grid.py` says where each of them lies. What was put in by hand is in `hand.py`. The Isthmus itself is made by the scripts in [art/isthmus](../isthmus/README.md).

They need Python with `numpy`, `scipy`, `opencv-python-headless`, `rasterio`, `pyproj` and `osmium`. Put this folder on `PYTHONPATH` and run them from an empty folder, in this order:

1. `fetch.py heights` and `fetch.py cover`, which read Copernicus and ESA WorldCover from their servers.
2. `lines.py`, which reads `<extract>-latest.osm.pbf` for the extracts `finland`, `karelia_republic`, `murmansk_oblast` and `leningrad_oblast` of download.openstreetmap.fr.
3. `make.py <sheet>` for each sheet.
4. `names.py`, which writes `beyond.json`: names, borders, trenches, roads and straits.
5. `between.py`, which writes `between.bin`: what the maps show between the grounds.
