# The scripts that made the ground of the Isthmus

They turn the sources named in [the ground of the Isthmus](../../docs/isthmus.md#sources) into the files in `crates/simulation/isthmus`. Run them again only to change the ground itself. What was put in by hand is in `hand.py`.

They need Python with `numpy`, `scipy`, `opencv-python-headless`, `scikit-image`, `rasterio`, `pyproj` and `pillow`. Run them from an empty folder with these downloads in it:

- `dl/maps`: the sheets 3044, 4012, 4014, 4021 to 4024, 4032, 4041 to 4043, 4111, 4113 and 4131 of [Topografinen_100000](https://vanhatpainetutkartat.maanmittauslaitos.fi/karjalankartat/), as `<number>_<name>.tif`.
- `dl/econ`: the sheets II-10, II-11, II-12, III-10 (1940) and III-11 of Taloudellinen_100000.
- `dl/dem`: the Copernicus tiles N60 and N61, E028 to E030.

Make a folder `g` for what they pass on to each other. Then, in this order:

1. `fetch.py dem` and `fetch.py cover`, which reads ESA WorldCover from its server.
2. `classify.py <sheet>` for II10, II11, II12, III10 and III11, and `georef.py <sheet>` for II11, III10 and III11. Copy `geo_II10.npz` from here into `g`: it says how II10 lies. Then `icp.py` and `mosaic.py`.
3. `topo.py <name>` for each sheet in `dl/maps`, such as `4041_RAASULI`, then `topomerge.py` and `roads1.py`.
4. `roads2.py`, `rails.py`, `areas.py` and `heights.py`.
5. `houses.py`, `front.py` and `bunkers.py`, which asks a server of OpenStreetMap, then `pack.py`.
6. `paved.py`, which finds out which of the roads are paved.
