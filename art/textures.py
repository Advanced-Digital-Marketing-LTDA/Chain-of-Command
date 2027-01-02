"""Packs photographs of real surfaces into the two pictures in game/textures/ that everything is covered with.

The photographs are CC0 and come from Poly Haven. They are kept in art/.photos, which isn't committed, so that each
is loaded only once. The surfaces lie below each other, in the order of SURFACES. surfaces.gdshaderinc and
models.py count on it.

surfaces_color.jpg says how much lighter or darker than its middle each point is, and how its color differs:
white is LIGHTEST times as light. surfaces_shape.webp has the slope in red and green, how rough it is in blue and
how high in alpha.
"""

import io
import json
import urllib.request
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).parent
PHOTOS = HERE / ".photos"
TEXTURES = HERE.parent / "game" / "textures"
SIDE = 1024
LIGHTEST = 2.5

# What each surface is called here and at Poly Haven.
SURFACES = [
    ("cloth", "poly_wool_herringbone"),
    ("steel", "green_metal_rust"),
    ("rust", "rust_coarse_01"),
    ("wood", "rough_wood"),
    ("planks", "weathered_planks"),
    ("concrete", "rough_concrete"),
    ("brick", "red_brick"),
    ("snow", "snow_02"),
    ("trodden", "snow_floor"),
    ("earth", "brown_mud_03"),
    ("rough", "snow_03"),
    ("pine_bark", "pine_bark"),
    ("spruce_bark", "bark_brown_02"),
    ("plain", None),
]
NAMES = [name for name, _ in SURFACES]


def load(url):
    request = urllib.request.Request(url, headers={"User-Agent": "game-art-script"})
    with urllib.request.urlopen(request) as answer:
        return answer.read()


def photo(asset, kind, size="1k", form="png"):
    """One picture of something at Poly Haven, such as its `Diffuse`."""
    PHOTOS.mkdir(exist_ok=True)
    kept = PHOTOS / f"{asset}_{kind}_{size}.{form}"
    if not kept.exists():
        listed = PHOTOS / f"{asset}.json"
        if not listed.exists():
            listed.write_bytes(load(f"https://api.polyhaven.com/files/{asset}"))
        kept.write_bytes(load(json.loads(listed.read_text())[kind][size][form]["url"]))
    return Image.open(io.BytesIO(kept.read_bytes()))


def numbers(picture, channels):
    """From 0 to 1, in this many channels. Some of the pictures have 16 bits."""
    values = np.asarray(picture, float)
    values /= 65535 if values.max() > 255 else 255
    if values.shape[:2] != (SIDE, SIDE):
        # Not every photograph is square.
        rows, columns = (np.arange(SIDE) * length // SIDE for length in values.shape[:2])
        values = values[rows][:, columns]
    if values.ndim == 2:
        values = values[:, :, None]
    return np.repeat(values, 3, axis=2)[:, :, :channels] if values.shape[2] < channels else values[:, :, :channels]


def linear(color):
    return np.where(color <= 0.04045, color / 12.92, ((color + 0.055) / 1.055) ** 2.4)


def srgb(light):
    return np.where(light <= 0.0031308, light * 12.92, 1.055 * np.maximum(light, 1e-9) ** (1 / 2.4) - 0.055)


def surface(name, asset):
    if asset is None:
        return np.full((SIDE, SIDE, 3), srgb(np.array(1 / LIGHTEST))), np.full((SIDE, SIDE, 4), (0.5, 0.5, 0.85, 0.5))
    light = linear(numbers(photo(asset, "Diffuse"), 3))
    if name == "snow":
        # Without the leaves and needles that lay on it.
        light = np.maximum(light.mean(axis=2, keepdims=True), np.percentile(light, 12)).repeat(3, axis=2)
    color = srgb(np.clip(light / light.mean(axis=(0, 1)) / LIGHTEST, 0, 1))
    high = numbers(photo(asset, "Displacement"), 1)
    low, top = np.percentile(high, (1, 99))
    shape = [numbers(photo(asset, "nor_gl"), 2), numbers(photo(asset, "Rough"), 1), np.clip((high - low) / max(top - low, 1e-6), 0, 1)]
    return color, np.concatenate(shape, axis=2)


def save(rows, name, steps=255, **how):
    """In fewer steps, a picture without losses takes much less space."""
    pixels = np.round(np.round(np.concatenate(rows) * steps) * 255 / steps).astype(np.uint8)
    Image.fromarray(pixels).save(TEXTURES / name, **how)


def main():
    TEXTURES.mkdir(exist_ok=True)
    colors, shapes = zip(*(surface(name, asset) for name, asset in SURFACES))
    # Its blocks end where a surface does, so that none gets a seam in the color of the next one.
    save(colors, "surfaces_color.jpg", quality=92, subsampling=0)
    save(shapes, "surfaces_shape.webp", steps=63, lossless=True, exact=True, method=6)


if __name__ == "__main__":
    main()
