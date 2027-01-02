"""Builds the trees, one metre tall, and writes them to game/models/ and game/textures/.

Their twigs are photographs of real ones from Poly Haven (CC0), put together to whole branches here. A tree close by
has a card for each branch. A tree far away is a picture of that tree on three cards that cross each other, one
of them lying flat for whoever looks from above.

Each picture has the colors and, in alpha, where anything is. Its `_snow` picture says in red where snow lies on it
and in green how light that snow is. The alpha of a corner's color says what it belongs to: TRUNK or CARD.
"""

import random
from pathlib import Path

import bpy  # First, because it brings mathutils along.
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from scipy import ndimage

from textures import TEXTURES, linear, photo, srgb

MODELS = Path(__file__).parent.parent / "game" / "models"
WIDE, LONG = 512, 1024
TRUNK, CARD = 0.0, 1.0
# How far the pictures of whole trees reach to each side, in metres for a tree of one metre.
HALF = 0.27
# Where a twig begins in the photographs, as parts of their width and height, and how far it is turned from upright.
FIR_TWIGS = [((0.483, 0.76), 0), ((0.808, 0.36), 0), ((0.79, 0.82), 0), ((0.305, 0.305), 0)]
PINE_TWIGS = [((0.137, 0.42), 0), ((0.672, 0.46), 90)]


def twigs(asset, begins):
    """Cuts single twigs out of a photograph. Each stands upright, with its beginning in the middle of the last row."""
    color = photo(asset, "twig_diff", "2k").convert("RGB")
    # In winter light, needles look greener and darker than in the studio.
    color = Image.merge("RGB", [band.point(lambda value, by=by: int(value * by)) for band, by in zip(color.split(), (0.66, 0.84, 0.78))])
    alpha = photo(asset, "twig_alpha", "2k").convert("L")
    parts, _ = ndimage.label(np.asarray(alpha) > 90)
    found = []
    for (x, y), turned in begins:
        x, y = int(x * color.width), int(y * color.height)
        near = parts[y - 60:y + 60, x - 60:x + 60]
        part = np.bincount(near[near > 0]).argmax()
        rows, columns = np.nonzero(parts == part)
        box = tuple(int(edge) for edge in (columns.min(), rows.min(), columns.max() + 1, rows.max() + 1))
        mask = Image.fromarray(np.where(parts == part, np.asarray(alpha), 0).astype(np.uint8))
        twig = color.copy()
        twig.putalpha(mask)
        twig = twig.crop(box).rotate(turned, expand=True)
        foot = np.nonzero(np.asarray(twig)[-12:, :, 3].max(axis=0) > 90)[0].mean()
        half = int(max(foot, twig.width - foot)) + 1
        whole = Image.new("RGBA", (2 * half, twig.height))
        whole.paste(twig, (int(half - foot), 0))
        found.append(whole)
    return found


def put(canvas, twig, at, angle, length, light):
    """Lays a twig on a picture from a place on, `angle` degrees clockwise from upright."""
    size = length / twig.height
    twig = twig.resize((max(int(twig.width * size), 2), max(int(length), 2)), Image.LANCZOS)
    twig = Image.merge("RGBA", [band.point(lambda value: min(int(value * light), 255)) for band in twig.split()[:3]] + [twig.getchannel("A")])
    room = Image.new("RGBA", (2 * max(twig.size), 2 * max(twig.size)))
    room.paste(twig, (room.width // 2 - twig.width // 2, room.height // 2 - twig.height))
    room = room.rotate(-angle, Image.BICUBIC)
    corner = (int(at[0]) - room.width // 2, int(at[1]) - room.height // 2)
    layer = Image.new("RGBA", canvas.size)
    layer.paste(room, corner)
    canvas.alpha_composite(layer)


def branch(kinds, seed, apart, side_angle, twig_long, bare, wide):
    """A whole branch, seen from above. It begins at the middle of the lowest row."""
    state = random.Random(seed)
    canvas = Image.new("RGBA", (WIDE, LONG))
    draw = ImageDraw.Draw(canvas)
    middle = WIDE / 2
    wood = (74, 58, 44, 255)
    laid = []
    steps = int((1 - bare) / apart)
    for step in range(steps):
        along = bare + step * apart + state.uniform(-0.3, 0.3) * apart
        side = 1 if step % 2 else -1
        angle = side * (side_angle + state.uniform(-9, 9))
        reach = wide * WIDE * (1 - along) ** 0.7 * min((along - bare) * 5 + 0.45, 1) * state.uniform(0.75, 1.0)
        start = np.array((middle, LONG * (1 - along * 0.93)))
        way = np.array((np.sin(np.radians(angle)), -np.cos(np.radians(angle))))
        end = start + way * reach * 0.85
        draw.line([tuple(start), tuple(end)], fill=wood, width=4)
        count = max(int(reach / (twig_long * 0.42)), 1)
        for index in range(count):
            part = (index + 0.35) / count
            for turns in (-1, 1):
                laid.append((along + part * 0.1, start + way * reach * 0.85 * part, angle + turns * state.uniform(28, 50), twig_long * state.uniform(0.7, 1.05) * (1 - 0.3 * part)))
        laid.append((along + 0.12, end - way * twig_long * 0.3, angle, twig_long))
    laid.append((2.0, np.array((middle, LONG * 0.07 + twig_long * 0.5)), 0, twig_long))
    draw.polygon([(middle - 7, LONG), (middle + 7, LONG), (middle + 2, LONG * 0.1), (middle - 2, LONG * 0.1)], fill=wood)
    for _, at, angle, length in sorted(laid, key=lambda twig: twig[0]):
        put(canvas, state.choice(kinds), at, angle, length, state.uniform(0.7, 1.1))
    return canvas


def snowed(canvas, seed, much):
    """Where snow has stayed on a branch, and how light it is: in clumps where its twigs are thickest, each on a twig."""
    there = np.asarray(canvas.getchannel("A"), float) / 255
    noise = np.random.default_rng(seed)

    def lumps(*sizes):
        all_sizes = sum(ndimage.gaussian_filter(noise.standard_normal(there.shape), size, mode="wrap") * size * weigh for size, weigh in sizes)
        return all_sizes / all_sizes.std()

    thick = ndimage.gaussian_filter(there, 9)
    clumps = np.clip((thick * 1.5 + lumps((22, 1.0), (8, 0.55)) * 0.24 - (1.05 - much)) * 2.2, 0, 1)
    # Between the twigs of a clump it has fallen through.
    on_twigs = np.clip((ndimage.gaussian_filter(there, 2.5) * 1.5 + lumps((5, 1.0), (2, 0.6)) * 0.22 - 0.72) * 3.0, 0, 1)
    lies = clumps * on_twigs
    high = ndimage.gaussian_filter(lies, 3) * 9 + lumps((6, 1.0), (2.5, 0.35)) * 0.9
    down, right = np.gradient(high)
    light = np.clip(0.88 - 0.3 * (down + right), 0.55, 1.0)
    return np.dstack([lies, light])


def spread(color, there):
    """Gives the gaps the color of what is next to them, so that no edge shows from afar."""
    nearest = ndimage.distance_transform_edt(there < 0.3, return_distances=False, return_indices=True)
    return color[tuple(nearest)]


def save_pictures(name, color, there, snow):
    picture = np.dstack([spread(color, there), there])
    Image.fromarray(np.round(picture * 255).astype(np.uint8)).save(TEXTURES / f"{name}.webp", quality=90, method=6, exact=True)
    snow = np.dstack([snow, np.zeros(there.shape)])
    Image.fromarray(np.round(snow * 255).astype(np.uint8)).save(TEXTURES / f"{name}_snow.webp", quality=85, method=6)


def branch_pictures(name, branches, much):
    """Puts two branches beside each other."""
    colors, there, snow = [], [], []
    for seed, canvas in enumerate(branches):
        pixels = np.asarray(canvas, float) / 255
        lies = snowed(canvas, seed, much)
        colors.append(pixels[:, :, :3])
        there.append(np.maximum(pixels[:, :, 3], np.clip(lies[:, :, 0] * 2 - 0.5, 0, 1)))
        snow.append(lies)
    joined = [np.concatenate(parts, axis=1) for parts in (colors, there, snow)]
    save_pictures(name, *joined)
    return joined


class Tree:
    def __init__(self):
        self.places, self.normals, self.uvs, self.colors, self.faces = [], [], [], [], []

    def add(self, places, normals, uvs, lights, belongs, faces):
        first = len(self.places)
        self.places += [np.array(place, float) for place in places]
        self.normals += [np.array(normal, float) / np.linalg.norm(normal) for normal in normals]
        self.uvs += uvs
        self.colors += [(light, light, light, belongs) for light in lights]
        self.faces += [tuple(first + corner for corner in face) for face in faces]

    def trunk(self, middles, radii, sides):
        places, normals, uvs, lights = [], [], [], []
        for middle, radius in zip(middles, radii):
            for side in range(sides + 1):
                angle = 2 * np.pi * side / sides
                out = np.array((np.cos(angle), 0, np.sin(angle)))
                places.append(np.array(middle) + out * radius)
                normals.append(out)
                # A tree is about 14 metres tall, and the photograph shows about one.
                uvs.append((side / sides, middle[1] * 14))
                lights.append(1.0)
        row = sides + 1
        faces = [face for ring in range(len(middles) - 1) for side in range(sides) for face in ((ring * row + side, (ring + 1) * row + side, ring * row + side + 1), (ring * row + side + 1, (ring + 1) * row + side, (ring + 1) * row + side + 1))]
        self.add(places, normals, uvs, lights, TRUNK, faces)

    def branch(self, start, angle, length, wide, bends, picture, roll=0.0, steps=3, sags=0.5, dark=0.35):
        """A card from the trunk outwards. `bends` are how high it goes at each step, as parts of its length."""
        out = np.array((np.cos(angle), 0, np.sin(angle)))
        aside = np.array((-np.sin(angle), 0, np.cos(angle))) * np.cos(roll) + np.array((0, 1, 0)) * np.sin(roll)
        places, normals, uvs, lights = [], [], [], []
        for step in range(steps + 1):
            along = step / steps
            high = np.interp(along, np.linspace(0, 1, len(bends)), bends)
            for side in (-1, 0, 1):
                place = np.array(start) + out * along * length + np.array((0, high * length - abs(side) * sags * wide, 0)) + aside * side * wide
                places.append(place)
                # As if the whole tree was one round thing, which hides that it is made of cards.
                normals.append(out * (0.35 + 0.5 * along) + aside * side * 0.35 + np.array((0, 0.75, 0)))
                uvs.append(((picture + 0.5 + side * 0.49) / 2, 1 - along))
                lights.append(dark + (1 - dark) * min(along * 1.25 + 0.1 * abs(side), 1.0))
        faces = []
        for step in range(steps):
            for side in range(2):
                a = step * 3 + side
                faces += [(a, a + 1, a + 3), (a + 1, a + 4, a + 3)]
        self.add(places, normals, uvs, lights, CARD, faces)

    def write(self, name):
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata([tuple(place) for place in self.places], [], self.faces)
        corners = [corner for face in mesh.polygons for corner in face.vertices]
        uv = mesh.uv_layers.new(name="UVMap")
        # Pictures begin at their top here, and at their bottom in Blender.
        uv.data.foreach_set("uv", np.array([(self.uvs[corner][0], 1 - self.uvs[corner][1]) for corner in corners], "f").flatten())
        layer = mesh.color_attributes.new("Color", "FLOAT_COLOR", "CORNER")
        layer.data.foreach_set("color", np.array([self.colors[corner] for corner in corners], "f").flatten())
        mesh.color_attributes.active_color = layer
        mesh.polygons.foreach_set("use_smooth", [True] * len(mesh.polygons))
        mesh.normals_split_custom_set_from_vertices([tuple(normal) for normal in self.normals])
        thing = bpy.data.objects.new(name, mesh)
        bpy.context.scene.collection.objects.link(thing)
        bpy.ops.object.select_all(action="DESELECT")
        thing.select_set(True)
        bpy.context.view_layer.objects.active = thing
        bpy.ops.export_scene.gltf(
            filepath=str(MODELS / f"{name}.glb"), use_selection=True, export_yup=False, export_materials="NONE",
            export_vertex_color="ACTIVE", export_active_vertex_color_when_no_material=True, export_texcoords=True, export_animations=False,
        )
        print(f"{name}: {len(mesh.polygons)} triangles")
        bpy.data.objects.remove(thing)


def seen(tree, pictures, bark, looks_down, wide, high):
    """A photograph of a tree from the side, or from above, as colors, where anything is and where snow lies.

    It shows HALF to each side of the trunk, and from the side the whole tree."""
    color, there, snow = pictures
    tilt = np.pi / 2 if looks_down else 0.16
    right, up = np.array((1, 0, 0)), np.array((0, np.cos(tilt), -np.sin(tilt)))
    towards = np.array((0, np.sin(tilt), np.cos(tilt)))
    places = np.array(tree.places)
    tall = places[:, 1].max()
    x = (places @ right / HALF + 1) / 2 * wide
    y = (1 - places @ up / HALF) / 2 * high if looks_down else (1 - places @ up / tall) * high
    near = places @ towards
    shown = np.zeros((high, wide, 6))
    depth = np.full((high, wide), -np.inf)
    for face in tree.faces:
        a, b, c = face
        twice = (x[b] - x[a]) * (y[c] - y[a]) - (x[c] - x[a]) * (y[b] - y[a])
        if abs(twice) < 1e-9:
            continue
        left, top = (max(int(np.floor(min(axis[list(face)]))), 0) for axis in (x, y))
        rows, columns = np.mgrid[top:min(int(np.ceil(y[list(face)].max())) + 1, high), left:min(int(np.ceil(x[list(face)].max())) + 1, wide)]
        if rows.size == 0:
            continue
        px, py = columns + 0.5, rows + 0.5
        two = ((px - x[a]) * (y[c] - y[a]) - (x[c] - x[a]) * (py - y[a])) / twice
        three = ((x[b] - x[a]) * (py - y[a]) - (px - x[a]) * (y[b] - y[a])) / twice
        one = 1 - two - three
        inside = (one >= 0) & (two >= 0) & (three >= 0)
        mixed = lambda values: one * values[a] + two * values[b] + three * values[c]
        u, v = mixed([uv[0] for uv in tree.uvs]), mixed([uv[1] for uv in tree.uvs])
        light = mixed([shade[0] for shade in tree.colors])
        away = mixed(near)
        if tree.colors[a][3] == CARD:
            column, row = np.clip((u * there.shape[1]).astype(int), 0, there.shape[1] - 1), np.clip((v * there.shape[0]).astype(int), 0, there.shape[0] - 1)
            solid, tint, lies, pale = there[row, column] > 0.4, color[row, column], *np.moveaxis(snow[row, column], -1, 0)
            # From the side one sees the snow on top of a branch, or the branch from below.
            flat = np.cross(places[b] - places[a], places[c] - places[a])
            flat = flat * np.sign(flat[1])
            lies = lies * (1.0 if flat @ towards > 0 else 0.3)
        else:
            column, row = (u * bark.shape[1]).astype(int) % bark.shape[1], (v * bark.shape[0]).astype(int) % bark.shape[0]
            solid, tint, lies, pale = np.ones_like(u, bool), bark[row, column], np.zeros_like(u), np.ones_like(u)
        wins = inside & solid & (away > depth[rows, columns])
        depth[rows, columns] = np.where(wins, away, depth[rows, columns])
        new = np.dstack([tint * light[:, :, None], np.ones_like(u), lies, pale])
        shown[rows, columns] = np.where(wins[:, :, None], new, shown[rows, columns])
    return shown


def smaller(pixels, by):
    high, wide, channels = pixels.shape
    return pixels.reshape(high // by, by, wide // by, by, channels).mean(axis=(1, 3))


def far_away(name, tree, pictures, bark):
    """Two cards that stand across each other and one that lies in the crown."""
    size, finer = 512, 2
    side, above = (smaller(seen(tree, pictures, bark, down, size * finer, size * finer), finer) for down in (False, True))
    joined = np.concatenate([side, above], axis=1)
    there = joined[:, :, 3]
    save_pictures(name, joined[:, :, :3] / np.maximum(there, 1e-3)[:, :, None] * (there > 0)[:, :, None], np.clip(there * 1.3, 0, 1), np.clip(joined[:, :, 4:] / np.maximum(there, 1e-3)[:, :, None], 0, 1))
    far = Tree()
    tall = max(place[1] for place in tree.places)
    for along in (np.array((1, 0, 0)), np.array((0, 0, 1))):
        places = [along * x * HALF + np.array((0, y * tall, 0)) for x, y in ((-1, 0), (1, 0), (1, 1), (-1, 1))]
        normals = [along * x * 0.6 + np.array((0, 0.75, 0)) for x in (-1, 1, 1, -1)]
        far.add(places, normals, [(0.0, 1.0), (0.5, 1.0), (0.5, 0.0), (0.0, 0.0)], [1.0] * 4, CARD, [(0, 1, 2), (0, 2, 3)])
    places = [(x * HALF, tall * 0.42, z * HALF) for x, z in ((-1, 1), (1, 1), (1, -1), (-1, -1))]
    far.add(places, [(0, 1, 0)] * 4, [(0.5, 1.0), (1.0, 1.0), (1.0, 0.0), (0.5, 0.0)], [0.8] * 4, CARD, [(0, 1, 2), (0, 2, 3)])
    far.write(name)


def bark_of(asset, color):
    light = linear(np.asarray(photo(asset, "Diffuse").convert("RGB"), float) / 255)
    return np.clip(srgb(light / light.mean(axis=(0, 1)) * linear(np.array(color))), 0, 1)


def spruce_of(levels, counts, steps, wider):
    """`wider` makes up for having fewer branches."""
    tree = Tree()
    state = random.Random(3)
    tree.trunk([(0, -0.03, 0), (0.002, 0.3, 0), (0, 0.98, 0)], (0.014, 0.011, 0.002), 7)
    for level in range(levels):
        part = level / (levels - 1)
        high = 0.1 + 0.83 * part**0.92
        count = round(counts[0] + (counts[1] - counts[0]) * part)
        begins = state.uniform(0, 6)
        for index in range(count):
            angle = begins + 2 * np.pi * (index + state.uniform(-0.22, 0.22)) / count
            length = (0.205 * (1 - part) ** 0.8 + 0.032) * state.uniform(0.78, 1.1)
            droop = 0.5 * (1 - part) + state.uniform(-0.08, 0.08)
            # The lower ones hang, with their tips turned up again. The highest ones point upwards.
            bends = (0.0, 0.1 - 0.3 * droop, 0.14 - 0.75 * droop, 0.3 - 1.15 * droop)
            tree.branch((0, high + state.uniform(-0.016, 0.016), 0), angle, length, length * 0.5 * wider, bends, (level + index) % 2, roll=state.uniform(-0.25, 0.25), steps=steps)
    for index in range(3):
        angle = index * np.pi * 2 / 3
        tree.branch((0, 0.9, 0), angle, 0.03, 0.028, (0.0, 1.2, 2.4, 3.3), index % 2, steps=steps, dark=0.8)
    return tree


def spruce():
    kinds = twigs("fir_tree_01", FIR_TWIGS)
    pictures = branch_pictures("spruce", [branch(kinds, seed, 0.05, 52, 120, 0.06, 0.52) for seed in (1, 2)], much=0.6)
    tree = spruce_of(17, (6, 3), 3, 1.0)
    tree.write("spruce")
    spruce_of(12, (5, 3), 1, 1.25).write("spruce_mid")
    far_away("spruce_far", tree, pictures, bark_of("bark_brown_02", (0.27, 0.22, 0.19)))


def pine_of(count, steps, wider):
    tree = Tree()
    state = random.Random(4)
    bend = [(0, -0.03, 0), (0.008, 0.3, 0.004), (0.0, 0.62, 0.012), (0.012, 0.95, 0.0)]
    tree.trunk(bend, (0.0165, 0.013, 0.009, 0.002), 7)
    for index in range(count):
        part = index / (count - 1)
        high = 0.5 + 0.46 * part
        angle = index * 2.4 + state.uniform(-0.3, 0.3)
        # Round at the top, with single branches further down.
        length = (0.17 * np.sin(np.pi * (0.16 + 0.8 * part) ** 0.75) + 0.035) * state.uniform(0.6, 1.15)
        rises = 0.12 + 0.55 * part + state.uniform(-0.15, 0.15)
        x, _, z = (np.interp(high, [place[1] for place in bend], [place[axis] for place in bend]) for axis in range(3))
        tree.branch((x, high, z), angle, length, length * 0.52 * wider, (0.0, rises * 0.35, rises * 0.8, rises * 1.1), index % 2, roll=state.uniform(-0.5, 0.5), steps=steps, dark=0.45)
    for index in range(3):
        angle = index * np.pi * 2 / 3
        tree.branch((0.012, 0.92, 0), angle, 0.045, 0.04, (0.0, 0.8, 1.3, 1.7), index % 2, steps=steps, dark=0.8)
    return tree


def pine():
    kinds = twigs("pine_tree_01", PINE_TWIGS)
    pictures = branch_pictures("pine", [branch(kinds, seed, 0.09, 44, 150, 0.24, 0.66) for seed in (5, 6)], much=0.5)
    tree = pine_of(62, 3, 1.0)
    tree.write("pine")
    pine_of(44, 1, 1.25).write("pine_mid")
    far_away("pine_far", tree, pictures, bark_of("pine_bark", (0.4, 0.27, 0.2)))


if __name__ == "__main__":
    spruce()
    pine()
