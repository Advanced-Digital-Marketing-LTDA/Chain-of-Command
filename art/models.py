"""Builds everything that doesn't bend but trees, and writes it to game/models/*.glb.

Metres, with y up. Everything stands on the origin and faces -z, except what is held in the hands: that has its
origin in the notch of the rear sight. Colors are baked into the corners, together with how much sky each one sees.
"""

import random
import sys
from pathlib import Path

import bpy  # First, because it brings bmesh and mathutils along.
import bmesh
import numpy as np
from mathutils import Matrix, Vector, noise
from mathutils.bvhtree import BVHTree

from textures import NAMES

MODELS = Path(__file__).parent.parent / "game" / "models"

SNOW = (0.86, 0.89, 0.94)
OLIVE = (0.31, 0.36, 0.22)
OLIVE_DARK = (0.23, 0.27, 0.17)
WHITE = (0.74, 0.76, 0.77)
RUBBER = (0.08, 0.08, 0.08)
TRACK = (0.15, 0.14, 0.13)
STEEL = (0.13, 0.14, 0.16)
BRIGHT = (0.36, 0.38, 0.41)
BURNT = (0.10, 0.09, 0.085)
RUST = (0.27, 0.15, 0.09)
LOG = (0.30, 0.21, 0.14)
LOG_DARK = (0.22, 0.155, 0.10)
LOG_END = (0.50, 0.38, 0.25)
EARTH = (0.21, 0.17, 0.14)
CONCRETE = (0.42, 0.42, 0.41)
DARK = (0.03, 0.03, 0.035)
CANVAS = (0.42, 0.39, 0.29)
CHESTNUT = (0.36, 0.20, 0.11)
MANE = (0.55, 0.42, 0.26)
HOOF = (0.12, 0.10, 0.09)
LEATHER = (0.16, 0.10, 0.07)
SKIN = (0.76, 0.55, 0.44)
FUR = (0.33, 0.30, 0.27)
GLASS = (0.10, 0.13, 0.16)
GREY_BELOW = (0.52, 0.55, 0.57)
BLUE_BELOW = (0.50, 0.60, 0.68)
BRICK = (0.36, 0.19, 0.14)
RED_PAINT = (0.38, 0.13, 0.10)
BIRCH = (0.46, 0.27, 0.13)
DARK_BIRCH = (0.36, 0.20, 0.10)
MITTEN = (0.38, 0.35, 0.30)
SLEEVE = (0.78, 0.81, 0.86)
BRASS = (0.72, 0.53, 0.22)

RED_PAINT_DARK = (0.334, 0.114, 0.088)
FRAME = (0.72, 0.72, 0.7)
SOOTY_SNOW = (0.60, 0.59, 0.59)
THROWN_EARTH = (0.36, 0.33, 0.31)
DEEP_EARTH = (0.13, 0.105, 0.09)
DEEPEST_EARTH = (0.09, 0.075, 0.065)
GRANITE = (0.33, 0.325, 0.32)
MOSSY = (0.24, 0.25, 0.2)
BLOOD = (0.30, 0.03, 0.03)

# What each color is the paint of, by the names in textures.py. Every color has to be here.
MADE_OF = {
    "snow": (SNOW,), "steel": (OLIVE, OLIVE_DARK, STEEL, BRIGHT, GREY_BELOW, BLUE_BELOW, BRASS, WHITE, TRACK), "rust": (RUST, BURNT),
    "wood": (LOG, LOG_DARK, LOG_END), "planks": (RED_PAINT, RED_PAINT_DARK, FRAME, BIRCH, DARK_BIRCH), "rough": (SOOTY_SNOW,), "earth": (EARTH, THROWN_EARTH, DEEP_EARTH, DEEPEST_EARTH), "concrete": (CONCRETE, GRANITE, MOSSY), "brick": (BRICK,),
    "cloth": (CANVAS, FUR, MITTEN, SLEEVE, MANE, LEATHER), "plain": (BLOOD, RUBBER, DARK, GLASS, SKIN, HOOF, CHESTNUT),
}
PAINTS = {color: name for name, colors in MADE_OF.items() for color in colors}


def linear(color):
    color = np.array(color, float)
    return np.where(color <= 0.04045, color / 12.92, ((color + 0.055) / 1.055) ** 2.4)


class Model:
    def __init__(self):
        self.mesh = bmesh.new()
        self.paint = self.mesh.faces.layers.int.new("paint")
        self.on_the_photo = self.mesh.loops.layers.uv.new("UVMap")
        self.paints = []

    def add(self, part, color, at=(0, 0, 0), turned=None, along=None, is_round=False):
        """Takes over the faces of another mesh. Its grain runs `along` an axis, which is the longest one if nothing
        is given. Around something round it goes on without a break."""
        self.paints.append((color, NAMES.index(PAINTS[color])))
        places = np.array([vertex.co for vertex in part.verts])
        size = np.ptp(places, axis=0)
        grain = int(np.argmax(size)) if along is None else along
        across = [axis for axis in range(3) if axis != grain]
        middle = (places.max(axis=0) + places.min(axis=0)) / 2
        radius = float(size[across].mean()) / 2
        # No two parts show the same piece of the photograph.
        aside = np.random.default_rng(len(self.paints)).uniform(0, 5, 2)
        part.normal_update()
        place = Matrix.Translation(at) @ (turned.to_4x4() if turned else Matrix())
        new = {vertex: self.mesh.verts.new(place @ vertex.co) for vertex in part.verts}
        for face in part.faces:
            mine = self.mesh.faces.new([new[vertex] for vertex in face.verts])
            mine[self.paint] = len(self.paints) - 1
            faces = int(np.argmax(np.abs(face.normal)))
            first = None
            for corner, vertex in zip(mine.loops, face.verts):
                place = np.array(vertex.co)
                if faces == grain:
                    u, v = place[across[0]], place[across[1]]
                elif is_round:
                    angle = np.arctan2(place[across[1]] - middle[across[1]], place[across[0]] - middle[across[0]])
                    first = angle if first is None else first
                    angle = first + (angle - first + np.pi) % (2 * np.pi) - np.pi
                    u, v = angle * radius, place[grain]
                else:
                    u, v = place[3 - grain - faces], place[grain]
                corner[self.on_the_photo].uv = (u + aside[0], v + aside[1])
        part.free()

    def box(self, at, size, color, turned=None, bevel=0.0, taper=(1.0, 1.0)):
        """`taper` is how wide and how long its top is, as parts of its bottom."""
        part = bmesh.new()
        bmesh.ops.create_cube(part, size=1.0)
        for vertex in part.verts:
            top = vertex.co.y > 0
            vertex.co = Vector((vertex.co.x * size[0] * (taper[0] if top else 1), vertex.co.y * size[1], vertex.co.z * size[2] * (taper[1] if top else 1)))
        if bevel:
            bmesh.ops.bevel(part, geom=part.edges[:], offset=bevel, segments=1, affect="EDGES", profile=0.5)
        self.add(part, color, at, turned)

    def rod(self, start, end, radius, color, sides=8, thin=None, caps=True):
        """A round bar from here to there. `thin` is its radius at the end."""
        start, end = Vector(start), Vector(end)
        way = end - start
        part = bmesh.new()
        bmesh.ops.create_cone(part, cap_ends=caps, segments=sides, radius1=radius, radius2=radius if thin is None else thin, depth=way.length)
        self.add(part, color, (start + end) / 2, Vector((0, 0, 1)).rotation_difference(way).to_matrix(), along=2, is_round=True)

    def loft(self, rings, color, sides=8, caps=True, squared=1.0):
        """Through rings that are given by their middle, half their width and half their height, and stand across
        the z axis. Below 1, `squared` makes them more like boxes."""
        part = bmesh.new()
        loops = []
        for middle, wide, high in rings:
            loop = []
            for side in range(sides):
                angle = 2 * np.pi * (side + 0.5) / sides
                x, y = np.cos(angle), np.sin(angle)
                x, y = np.sign(x) * abs(x) ** squared, np.sign(y) * abs(y) ** squared
                loop.append(part.verts.new((middle[0] + x * wide, middle[1] + y * high, middle[2])))
            loops.append(loop)
        for one, other in zip(loops, loops[1:]):
            for side in range(sides):
                part.faces.new((one[side], one[(side + 1) % sides], other[(side + 1) % sides], other[side]))
        if caps:
            part.faces.new(loops[0])
            part.faces.new(loops[-1][::-1])
        bmesh.ops.recalc_face_normals(part, faces=part.faces)
        self.add(part, color, along=2, is_round=True)

    def outline(self, points, wide, color, x=0.0, bevel=0.0):
        """A plate seen from the side: its corners as z and y, and how wide it is."""
        part = bmesh.new()
        left = [part.verts.new((-wide / 2, y, z)) for z, y in points]
        right = [part.verts.new((wide / 2, y, z)) for z, y in points]
        part.faces.new(left)
        part.faces.new(right[::-1])
        for index in range(len(points)):
            after = (index + 1) % len(points)
            part.faces.new((left[after], left[index], right[index], right[after]))
        bmesh.ops.recalc_face_normals(part, faces=part.faces)
        if bevel:
            bmesh.ops.bevel(part, geom=part.edges[:], offset=bevel, segments=1, affect="EDGES", profile=0.5)
        self.add(part, color, (x, 0, 0))

    def write(self, name, snow=0.0, sees=1.2, on_the_ground=True, sharp=0.6, shade=0.8, repaint=None):
        """`snow` is how much of it lies on whatever looks up. `sees` is how far off something still shades."""
        mesh = bpy.data.meshes.new(name)
        bmesh.ops.triangulate(self.mesh, faces=self.mesh.faces[:])
        tree_mesh = self.mesh.copy()
        if on_the_ground:
            ground = [tree_mesh.verts.new(corner) for corner in ((-50, 0, -50), (-50, 0, 50), (50, 0, 50), (50, 0, -50))]
            tree_mesh.faces.new(ground)
        tree = BVHTree.FromBMesh(tree_mesh)
        rays = [Vector(ray) for ray in sphere(72)]
        colors = []
        for face in self.mesh.faces:
            face.smooth = True
            color, surface = self.paints[face[self.paint]]
            color = np.array(color)
            if repaint:
                color, surface = repaint(color), NAMES.index("rust")
            middle = face.calc_center_median()
            if snow >= 0.5 and face.normal.y > 0.55 and tree.ray_cast(middle + face.normal * 0.01, Vector((0, 1, 0)), 3.0)[3] is None:
                surface = NAMES.index("snow")
            for corner in face.loops:
                start = corner.vert.co.lerp(middle, 0.12) + face.normal * 0.002 * max(1.0, sees)
                free = [ray for ray in rays if ray.dot(face.normal) > 0.08]
                blocked = 0.0
                for ray in free:
                    distance = tree.ray_cast(start, ray, sees)[3]
                    if distance is not None:
                        blocked += 1.0 - 0.6 * distance / sees
                open_sky = 1.0 - blocked / len(free)
                shown = color
                if snow and face.normal.y > 0.55 and tree.ray_cast(start, Vector((0, 1, 0)), 3.0)[3] is None:
                    shown = color * (1 - snow) + np.array(SNOW) * snow
                colors.append((*linear(shown * (1 - shade * (1 - open_sky))), surface / 15))
        self.mesh.to_mesh(mesh)
        mesh.set_sharp_from_angle(angle=sharp)
        layer = mesh.color_attributes.new("Color", "FLOAT_COLOR", "CORNER")
        layer.data.foreach_set("color", np.array(colors, "f").flatten())
        mesh.color_attributes.active_color = layer
        thing = bpy.data.objects.new(name, mesh)
        bpy.context.scene.collection.objects.link(thing)
        bpy.ops.object.select_all(action="DESELECT")
        thing.select_set(True)
        bpy.context.view_layer.objects.active = thing
        MODELS.mkdir(exist_ok=True)
        bpy.ops.export_scene.gltf(
            filepath=str(MODELS / f"{name}.glb"), use_selection=True, export_yup=False, export_materials="NONE",
            export_vertex_color="ACTIVE", export_active_vertex_color_when_no_material=True, export_texcoords=True, export_animations=False,
        )
        print(f"{name}: {len(mesh.polygons)} triangles")
        bpy.data.objects.remove(thing)


def sphere(count):
    index = np.arange(count) + 0.5
    height, angle = 1 - 2 * index / count, np.pi * (1 + 5**0.5) * index
    flat = np.sqrt(1 - height**2)
    return np.stack([flat * np.cos(angle), height, flat * np.sin(angle)], axis=1)


def about(axis, angle):
    return Matrix.Rotation(angle, 3, axis)


# --- Vehicles and guns ---


def burnt(color):
    """The paint of a wreck: soot, with rust where it was lightest."""
    light = float(np.mean(color))
    return np.array(BURNT) * (1 - light) + np.array(RUST) * light if light < 0.6 else np.array(BURNT) * 1.6


def running_gear(model, x, wide, length, high, wheels, wheel, returns):
    """A track with its links, the road wheels inside it and the rollers that carry it back."""
    half = length / 2
    slope = high * 0.42
    outline = [(-half + slope, 0.03), (half - slope, 0.03), (half - 0.06, high * 0.42), (half - 0.02, high * 0.72), (half - 0.2, high), (-half + 0.2, high), (-half + 0.02, high * 0.72), (-half + 0.06, high * 0.42)]
    thick = 0.06
    points = np.array(outline)
    middle = points.mean(axis=0)
    inner = [tuple(point + (middle - point) / np.linalg.norm(middle - point) * thick) for point in points]
    part = bmesh.new()
    rows = [[part.verts.new((side * wide / 2, y, z)) for z, y in line] for side in (-1, 1) for line in (outline, inner)]
    count = len(outline)
    for a in range(count):
        b = (a + 1) % count
        out_left, in_left, out_right, in_right = rows
        for quad in ((out_left[a], out_left[b], out_right[b], out_right[a]), (in_left[b], in_left[a], in_right[a], in_right[b]), (out_left[b], out_left[a], in_left[a], in_left[b]), (out_right[a], out_right[b], in_right[b], in_right[a])):
            part.faces.new(quad)
    bmesh.ops.recalc_face_normals(part, faces=part.faces)
    model.add(part, TRACK, (x, 0, 0))
    # The links.
    for a in range(count):
        start, end = points[a], points[(a + 1) % count]
        steps = max(int(np.linalg.norm(end - start) / 0.22), 1)
        lies = np.arctan2(end[1] - start[1], end[0] - start[0])
        for step in range(steps):
            z, y = start + (end - start) * (step + 0.5) / steps
            model.box((x, y, z), (wide * 1.04, 0.05, 0.07), RUBBER, about("X", -lies))
    outside = np.sign(x)
    for index in range(wheels):
        z = (index - (wheels - 1) / 2) * (length - 2 * slope) / (wheels - 1)
        model.rod((x - wide * 0.3, 0.06 + thick + wheel, z), (x + wide * 0.3, 0.06 + thick + wheel, z), wheel, RUBBER, sides=10)
        model.rod((x, 0.06 + thick + wheel, z), (x + outside * wide * 0.36, 0.06 + thick + wheel, z), wheel * 0.72, OLIVE_DARK, sides=10)
    for z, size in ((-half + 0.33, 0.2), (half - 0.33, 0.2)):
        model.rod((x - wide * 0.3, high * 0.68, z), (x + wide * 0.34, high * 0.68, z), high * size, OLIVE_DARK, sides=10)
    for index in range(returns):
        z = (index - (returns - 1) / 2) * length * 0.62 / max(returns - 1, 1)
        model.rod((x - wide * 0.3, high - 0.16, z), (x + wide * 0.32, high - 0.16, z), 0.09, RUBBER, sides=8)


def rivets(model, x, y, zs):
    for z in zs:
        model.box((x, y, z), (0.02, 0.03, 0.03), OLIVE)


def t26_hull():
    model = Model()
    for side in (-1, 1):
        running_gear(model, 1.03 * side, 0.28, 4.6, 0.86, 8, 0.145, 4)
        model.box((1.02 * side, 0.93, 0.05), (0.42, 0.03, 4.2), OLIVE)
        model.box((1.02 * side, 1.03, 1.35), (0.3, 0.16, 0.9), OLIVE_DARK, bevel=0.015)
    # The hull, with its stepped front.
    model.outline([(-2.15, 0.42), (-2.25, 0.62), (-1.95, 0.88), (-1.25, 0.95), (-1.1, 1.42), (0.85, 1.42), (0.95, 1.2), (2.05, 1.12), (2.2, 0.5), (1.9, 0.36), (-1.9, 0.36)], 1.62, OLIVE, bevel=0.015)
    model.box((0, 1.2, -0.1), (2.0, 0.44, 1.75), OLIVE, bevel=0.02)
    model.box((0.35, 1.22, -1.13), (0.55, 0.34, 0.08), OLIVE_DARK, bevel=0.015)
    model.box((0.35, 1.26, -1.18), (0.3, 0.05, 0.03), DARK)
    model.box((0, 1.25, 1.45), (0.95, 0.12, 0.8), OLIVE_DARK, bevel=0.015)
    for slat in range(5):
        model.box((0, 1.32, 1.15 + slat * 0.15), (0.85, 0.02, 0.06), DARK)
    model.rod((-0.5, 1.2, 2.05), (0.5, 1.2, 2.05), 0.11, RUST, sides=8)
    for side in (-1, 1):
        model.rod((0.6 * side, 1.02, -1.95), (0.6 * side, 1.02, -2.1), 0.09, BRIGHT, sides=8)
        rivets(model, 1.005 * side, 1.38, np.arange(-0.85, 0.8, 0.2))
        model.box((0.7 * side, 0.52, -2.24), (0.09, 0.12, 0.08), OLIVE_DARK)
    return model


def add_a_turret(model, radius, low, high, bustle, barrel, caliber):
    model.rod((0, low, 0), (0, high, 0), radius, OLIVE, sides=16, thin=radius * 0.97)
    model.box((0, (low + high) / 2 + 0.03, radius + bustle / 2 - 0.12), (radius * 1.15, (high - low) * 0.8, bustle + 0.2), OLIVE, bevel=0.02)
    middle = (low + high) / 2
    # The mantlet, the gun and the machine gun beside it.
    model.box((0, middle, -radius - 0.04), (radius * 1.05, (high - low) * 0.68, 0.22), OLIVE_DARK, bevel=0.03)
    model.rod((0, middle, -radius - 0.1), (0, middle, -radius - 0.38), caliber * 1.7, OLIVE_DARK, sides=10)
    model.rod((0, middle, -radius - 0.3), (0, middle, -radius - barrel), caliber, OLIVE_DARK, sides=10, thin=caliber * 0.82)
    model.rod((0, middle, -radius - barrel + 0.01), (0, middle, -radius - barrel - 0.004), caliber * 0.6, DARK, sides=8)
    model.rod((radius * 0.36, middle, -radius - 0.1), (radius * 0.36, middle, -radius - 0.42), 0.028, STEEL, sides=6)
    for side in (-1, 1):
        model.rod((0.3 * side * radius / 0.75, high, 0.1), (0.3 * side * radius / 0.75, high + 0.05, 0.1), 0.24, OLIVE_DARK, sides=10)
        model.box((side * radius * 0.985, middle + 0.12, -0.2), (0.03, 0.06, 0.16), DARK)
    model.rod((-0.1, high, -0.32), (-0.1, high + 0.16, -0.32), 0.05, OLIVE_DARK, sides=6)


def t26_turret():
    model = Model()
    add_a_turret(model, 0.76, 1.42, 2.02, 0.5, 1.62, 0.045)
    return model


def t28_hull():
    model = Model()
    for side in (-1, 1):
        running_gear(model, 1.2 * side, 0.38, 7.3, 1.2, 12, 0.17, 4)
        # The skirt over the wheels, with its holes.
        model.box((1.42 * side, 0.86, 0), (0.03, 0.42, 5.4), OLIVE, bevel=0.01)
        for hole in range(6):
            model.box((1.438 * side, 0.72, -2.2 + hole * 0.88), (0.01, 0.13, 0.34), DARK)
        model.box((1.2 * side, 1.27, 0), (0.5, 0.03, 6.4), OLIVE)
        # One of the two small turrets in front.
        model.rod((0.72 * side, 1.35, -1.95), (0.72 * side, 1.98, -1.95), 0.48, OLIVE, sides=12, thin=0.46)
        model.box((0.72 * side, 1.72, -2.42), (0.24, 0.24, 0.14), OLIVE_DARK, bevel=0.03)
        model.rod((0.72 * side, 1.72, -2.45), (0.72 * side, 1.72, -2.95), 0.035, STEEL, sides=6)
        model.rod((0.72 * side, 1.98, -1.9), (0.72 * side, 2.02, -1.9), 0.25, OLIVE_DARK, sides=10)
    model.outline([(-3.55, 0.75), (-3.45, 1.1), (-2.6, 1.4), (-1.55, 1.4), (-1.45, 1.92), (1.35, 1.92), (1.5, 1.72), (3.3, 1.6), (3.55, 0.8), (3.2, 0.45), (-3.2, 0.45)], 1.85, OLIVE, bevel=0.02)
    model.box((0, 1.62, 0.0), (2.7, 0.62, 2.6), OLIVE, bevel=0.03)
    model.box((0, 1.66, -1.9), (0.5, 0.52, 0.8), OLIVE, bevel=0.02)
    model.box((0, 1.76, -2.31), (0.34, 0.07, 0.03), DARK)
    model.box((0, 1.74, 2.2), (1.4, 0.12, 1.3), OLIVE_DARK, bevel=0.02)
    model.rod((0, 1.78, 2.95), (0, 1.86, 2.95), 0.42, OLIVE_DARK, sides=14)
    for side in (-1, 1):
        model.rod((0.8 * side, 1.86, 1.7), (0.8 * side, 1.86, 3.2), 0.12, RUST, sides=8)
        rivets(model, 1.355 * side, 1.86, np.arange(-1.2, 1.2, 0.24))
    return model


def t28_turret():
    model = Model()
    add_a_turret(model, 0.98, 1.92, 2.62, 0.62, 1.95, 0.075)
    # The rail of the antenna runs around it.
    count = 14
    ring = [Vector((np.cos(np.pi * 2 * index / count) * 1.12, 2.72, np.sin(np.pi * 2 * index / count) * 1.12)) for index in range(count + 1)]
    for one, other in zip(ring, ring[1:]):
        model.rod(one, other, 0.018, OLIVE_DARK, sides=4, caps=False)
    for index in range(0, count, 3):
        model.rod(ring[index] * 0.86 + Vector((0, 0.38, 0)) - Vector((0, 0.15, 0)), ring[index], 0.014, OLIVE_DARK, sides=4, caps=False)
    return model


def truck(paint):
    model = Model()
    for side in (-1, 1):
        for z, twin in ((-1.72, False), (1.35, True)):
            for step in range(2 if twin else 1):
                x = (0.8 - step * 0.22) * side
                model.rod((x - 0.08, 0.4, z), (x + 0.08, 0.4, z), 0.4, RUBBER, sides=14)
                model.rod((x - 0.09, 0.4, z), (x + 0.09, 0.4, z), 0.2, paint, sides=8)
        model.outline([(-2.35, 0.55), (-2.2, 0.86), (-1.75, 0.95), (-1.3, 0.86), (-1.0, 0.5), (-0.2, 0.46), (-0.2, 0.4), (-1.05, 0.44), (-1.36, 0.78), (-1.75, 0.87), (-2.15, 0.78), (-2.28, 0.55)], 0.3, paint, x=0.8 * side)
        model.rod((0.42 * side, 0.98, -2.5), (0.42 * side, 0.98, -2.62), 0.11, BRIGHT, sides=10)
        model.box((0.36 * side, 0.62, 0.3), (0.09, 0.14, 4.7), RUBBER)
    model.loft([((0, 1.0, -2.45), 0.34, 0.34), ((0, 1.06, -1.5), 0.5, 0.42), ((0, 1.08, -1.25), 0.56, 0.44)], paint, sides=12, squared=0.6)
    model.box((0, 1.0, -2.46), (0.5, 0.5, 0.03), DARK, bevel=0.01)
    model.box((0, 0.6, -2.62), (1.5, 0.1, 0.05), RUBBER)
    # The cab.
    model.outline([(-1.28, 0.62), (-1.28, 1.3), (-1.15, 1.92), (-0.3, 1.95), (-0.25, 0.62)], 1.5, paint, bevel=0.03)
    model.box((0, 1.6, -1.23), (1.26, 0.42, 0.03), GLASS, about("X", -0.2))
    for side in (-1, 1):
        model.box((0.755 * side, 1.6, -0.72), (0.012, 0.42, 0.62), GLASS)
        model.box((0.76 * side, 1.12, -0.72), (0.012, 0.42, 0.66), paint)
    # The bed and its canvas.
    model.box((0, 0.88, 1.25), (1.95, 0.1, 2.7), LOG_DARK)
    for side in (-1, 1):
        model.box((0.96 * side, 1.12, 1.25), (0.05, 0.42, 2.7), LOG, bevel=0.008)
        for z in (0.1, 1.25, 2.4):
            model.box((0.99 * side, 1.12, z), (0.04, 0.44, 0.07), paint)
    model.box((0, 1.12, 2.6), (1.95, 0.42, 0.05), LOG)
    arch = [((0, 1.3, z), 0.93 + 0.012 * (index % 2), 0.86 - 0.03 * (index % 2)) for index, z in enumerate(np.linspace(-0.08, 2.58, 7))]
    model.loft(arch, CANVAS, sides=14, squared=0.62)
    return model


def sled(sheet, coat):
    """A sled with its load, a driver, and the horse before it in the middle of a step."""
    model = Model()
    # The horse, from its rump to its chest, and then its neck and head.
    model.loft([
        ((0, 1.2, 0.1), 0.1, 0.16), ((0, 1.18, -0.04), 0.25, 0.3), ((0, 1.14, -0.4), 0.29, 0.33), ((0, 1.1, -0.85), 0.3, 0.33),
        ((0, 1.14, -1.25), 0.27, 0.34), ((0, 1.2, -1.5), 0.2, 0.28), ((0, 1.22, -1.6), 0.1, 0.15),
    ], CHESTNUT, sides=12)
    for start, end, thick, thin in (((0, 1.24, -1.3), (0, 1.66, -1.84), 0.24, 0.14), ((0, 1.7, -1.76), (0, 1.42, -2.22), 0.13, 0.075)):
        model.rod(start, end, thick, CHESTNUT, sides=10, thin=thin)
    model.outline([(-1.2, 1.46), (-1.42, 1.62), (-1.72, 1.84), (-1.86, 1.82), (-1.74, 1.66), (-1.4, 1.4)], 0.06, MANE)
    model.rod((0, 1.3, 0.08), (0, 0.62, 0.26), 0.055, MANE, sides=7, thin=0.03)
    for side in (-1, 1):
        model.rod((0.06 * side, 1.78, -1.78), (0.075 * side, 1.93, -1.8), 0.035, CHESTNUT, sides=5, thin=0.005)
        # Knees and hooves. The legs that are across from each other step together.
        for hip, knee, hoof in (((1.0, -0.12), 0.58, 0.16), ((0.98, -1.36), 0.55, -0.2)):
            step = 0.2 * side * (1 if hoof > 0 else -1)
            top = (0.15 * side, hip[0], hip[1])
            middle = (0.15 * side, knee, hip[1] + step * 0.45)
            low = (0.15 * side, 0.1, hip[1] + step)
            model.rod(top, middle, 0.12, CHESTNUT, sides=8, thin=0.06)
            model.rod(middle, low, 0.055, CHESTNUT, sides=7, thin=0.04)
            model.rod(low, (low[0], 0.0, low[2] - 0.02), 0.055, HOOF, sides=8, thin=0.07)
        # A shaft from the collar to the sled, and a rein to the driver.
        model.rod((0.34 * side, 1.02, -1.32), (0.36 * side, 0.42, 0.95), 0.028, LOG, sides=6)
        model.rod((0.06 * side, 1.46, -2.02), (0.16 * side, 1.12, 1.3), 0.008, LEATHER, sides=4, caps=False)
        # A runner that bends up at its front, and its posts.
        for one, other in (((0.03, 3.3), (0.03, 1.15)), ((0.03, 1.15), (0.14, 0.92)), ((0.14, 0.92), (0.42, 0.82))):
            model.rod((0.42 * side, one[0], one[1]), (0.42 * side, other[0], other[1]), 0.035, LOG_DARK, sides=6)
        for z in (1.35, 2.2, 3.05):
            model.rod((0.42 * side, 0.03, z), (0.4 * side, 0.32, z), 0.03, LOG_DARK, sides=6)
    model.rod((-0.36, 1.06, -1.3), (-0.24, 1.72, -1.3), 0.025, LOG, sides=6)
    model.rod((0.36, 1.06, -1.3), (0.24, 1.72, -1.3), 0.025, LOG, sides=6)
    model.rod((-0.24, 1.72, -1.3), (0.24, 1.72, -1.3), 0.025, LOG, sides=6)
    model.loft([((0, 1.2, -1.27), 0.3, 0.37), ((0, 1.2, -1.38), 0.29, 0.36)], LEATHER, sides=12)
    # The bed and what lies on it, under a sheet with ropes around it.
    model.box((0, 0.35, 2.15), (0.95, 0.06, 2.3), LOG)
    model.loft([((0, 0.52, 1.72), 0.4, 0.15), ((0, 0.62, 1.9), 0.45, 0.27), ((0, 0.64, 2.5), 0.46, 0.3), ((0, 0.6, 3.05), 0.44, 0.25), ((0, 0.5, 3.25), 0.38, 0.13)], sheet, sides=12, squared=0.6)
    for z in (2.0, 2.45, 2.9):
        model.loft([((0, 0.63, z - 0.015), 0.475, 0.312), ((0, 0.63, z + 0.015), 0.475, 0.312)], LEATHER, sides=12, squared=0.6)
    # The driver sits at the front of it.
    model.rod((0, 0.66, 1.5), (0, 1.2, 1.56), 0.2, coat, sides=10, thin=0.17)
    model.rod((0, 1.18, 1.56), (0, 1.42, 1.54), 0.085, SKIN, sides=10)
    model.rod((0, 1.37, 1.55), (0, 1.52, 1.55), 0.115, FUR, sides=10, thin=0.1)
    for side in (-1, 1):
        model.rod((0.11 * side, 0.68, 1.5), (0.14 * side, 0.64, 1.08), 0.09, coat, sides=8, thin=0.07)
        model.rod((0.14 * side, 0.64, 1.1), (0.14 * side, 0.36, 0.98), 0.07, LEATHER, sides=8)
        model.rod((0.2 * side, 1.16, 1.54), (0.15 * side, 1.1, 1.26), 0.065, coat, sides=8, thin=0.05)
    return model


def wings(model, span, chord, at, color, thick=0.16, sweep=0.35, rises=0.0):
    """Both wings in one piece, thinner and narrower towards their tips. `at` is the middle of their front edge."""
    x, y, z = at
    for side in (-1, 1):
        part = bmesh.new()
        ends = []
        for out, width, deep, back in ((0.0, chord, thick, 0.0), (span / 2, chord * 0.45, thick * 0.35, sweep)):
            corners = ((0.0, 0.0), (0.3, 0.5), (1.0, 0.0), (0.3, -0.5))
            high = y + rises * out
            ends.append([part.verts.new((x + side * out, high + up * deep, z + back + along * width)) for along, up in corners])
        for index in range(4):
            after = (index + 1) % 4
            part.faces.new((ends[0][index], ends[0][after], ends[1][after], ends[1][index]))
        part.faces.new(ends[1])
        bmesh.ops.recalc_face_normals(part, faces=part.faces)
        model.add(part, color)


def propeller(model, at, radius, across):
    """Blades that turn too fast to be seen one by one, as a thin cross. `across` is how wide each is."""
    x, y, z = at
    model.rod((x, y, z - 0.25), (x, y, z + 0.1), 0.05, DARK, sides=8, thin=0.16)
    for angle in (0.5, 0.5 + np.pi / 2):
        model.box((x, y, z - 0.1), (2 * radius, across, 0.03), DARK, about("Z", angle))


def bomber(paint, below):
    """A bomber with two engines, about as large as the Bristol Blenheim and the Tupolev SB."""
    model = Model()
    model.loft([
        ((0, 0, -5.9), 0.18, 0.2), ((0, 0.02, -5.4), 0.5, 0.52), ((0, 0.06, -4.0), 0.62, 0.72), ((0, 0.08, -1.5), 0.62, 0.78),
        ((0, 0.1, 1.5), 0.52, 0.66), ((0, 0.2, 5.0), 0.24, 0.34), ((0, 0.26, 6.4), 0.06, 0.1),
    ], paint, sides=12)
    model.loft([((0, 0.02, -5.95), 0.2, 0.22), ((0, 0.04, -5.35), 0.52, 0.54), ((0, 0.06, -4.9), 0.57, 0.6)], GLASS, sides=12)
    model.loft([((0, 0.72, -3.9), 0.1, 0.05), ((0, 0.82, -3.2), 0.38, 0.26), ((0, 0.82, -1.9), 0.3, 0.16)], GLASS, sides=8)
    model.loft([((0, 0.7, 0.7), 0.2, 0.1), ((0, 0.8, 1.2), 0.34, 0.3), ((0, 0.72, 1.9), 0.2, 0.1)], GLASS, sides=8)
    wings(model, 18.5, 3.4, (0, -0.05, -2.3), paint, thick=0.5, sweep=0.9, rises=0.06)
    wings(model, 18.3, 3.3, (0, -0.2, -2.25), below, thick=0.3, sweep=0.9, rises=0.07)
    for side in (-1, 1):
        x = 2.75 * side
        model.loft([((x, 0.05, -4.1), 0.5, 0.5), ((x, 0.05, -3.9), 0.62, 0.62), ((x, 0.05, -2.9), 0.62, 0.62), ((x, 0.0, -0.8), 0.45, 0.45), ((x, 0.05, 1.2), 0.1, 0.1)], paint, sides=12)
        model.rod((x, 0.05, -4.13), (x, 0.05, -4.0), 0.47, DARK, sides=12)
        propeller(model, (x, 0.05, -4.3), 1.6, 0.16)
    wings(model, 6.0, 1.7, (0, 0.34, 4.6), paint, thick=0.14, sweep=0.4)
    model.outline([(4.2, 0.4), (5.3, 2.1), (6.1, 2.15), (6.5, 0.3)], 0.12, paint)
    return model


def fighter(paint, below):
    """A fighter with one engine and wheels that stay out, about as large as the Fokker D.XXI."""
    model = Model()
    model.loft([
        ((0, 0, -3.3), 0.52, 0.52), ((0, 0, -3.1), 0.64, 0.64), ((0, 0, -2.1), 0.62, 0.66), ((0, 0.05, -0.4), 0.46, 0.66),
        ((0, 0.08, 1.2), 0.34, 0.5), ((0, 0.14, 4.2), 0.05, 0.14),
    ], paint, sides=12)
    model.rod((0, 0, -3.34), (0, 0, -3.2), 0.5, DARK, sides=12)
    propeller(model, (0, 0, -3.5), 1.5, 0.15)
    model.loft([((0, 0.62, -0.9), 0.14, 0.05), ((0, 0.78, -0.4), 0.3, 0.24), ((0, 0.74, 0.5), 0.22, 0.12)], GLASS, sides=8)
    wings(model, 11.0, 2.2, (0, -0.35, -1.9), paint, thick=0.34, sweep=0.5, rises=0.07)
    wings(model, 10.9, 2.1, (0, -0.45, -1.85), below, thick=0.2, sweep=0.5, rises=0.075)
    for side in (-1, 1):
        model.rod((0.95 * side, -0.35, -1.5), (1.05 * side, -1.45, -1.9), 0.1, paint, sides=8)
        model.loft([((1.05 * side, -1.5, -2.35), 0.05, 0.08), ((1.05 * side, -1.5, -1.95), 0.15, 0.34), ((1.05 * side, -1.45, -1.2), 0.05, 0.06)], paint, sides=8)
        model.rod((1.0 * side, -1.72, -1.95), (1.1 * side, -1.72, -1.95), 0.3, RUBBER, sides=12)
    wings(model, 3.4, 1.1, (0, 0.2, 3.1), paint, thick=0.1, sweep=0.3)
    model.outline([(2.9, 0.25), (3.7, 1.3), (4.2, 1.3), (4.5, 0.15)], 0.08, paint)
    return model


def bomb():
    model = Model()
    model.loft([((0, 0, -0.55), 0.03, 0.03), ((0, 0, -0.35), 0.13, 0.13), ((0, 0, 0.15), 0.13, 0.13), ((0, 0, 0.5), 0.04, 0.04)], OLIVE_DARK, sides=8)
    for angle in (0.0, np.pi / 2):
        model.box((0, 0, 0.55), (0.3, 0.012, 0.25), OLIVE_DARK, about("Z", angle))
    return model


def tank_gun():
    """The Bofors gun, 37 mm."""
    model = Model()
    model.rod((0, 0.98, 0.35), (0, 0.98, -1.35), 0.038, OLIVE_DARK, sides=10, thin=0.03)
    model.rod((0, 0.98, -1.3), (0, 0.98, -1.4), 0.045, OLIVE_DARK, sides=10)
    model.box((0, 0.99, 0.42), (0.16, 0.2, 0.34), STEEL, bevel=0.015)
    model.rod((0, 0.88, 0.3), (0, 0.88, -0.65), 0.045, OLIVE_DARK, sides=8)
    model.outline([(0.55, 0.68), (-0.35, 0.68), (-0.28, 0.86), (0.4, 0.86)], 0.2, OLIVE)
    for side in (-1, 1):
        model.box((0.36 * side, 0.98, -0.2), (0.56, 0.72, 0.02), OLIVE, about("X", 0.14), taper=(0.86, 1))
        model.rod((0.53 * side, 0.4, 0.05), (0.65 * side, 0.4, 0.05), 0.4, RUBBER, sides=16)
        model.rod((0.52 * side, 0.4, 0.05), (0.66 * side, 0.4, 0.05), 0.3, OLIVE, sides=12)
        model.rod((0.1 * side, 0.52, 0.2), (0.62 * side, 0.1, 2.0), 0.045, OLIVE_DARK, sides=6)
        model.box((0.63 * side, 0.12, 2.02), (0.2, 0.24, 0.05), OLIVE_DARK)
    model.rod((-0.55, 0.4, 0.05), (0.55, 0.4, 0.05), 0.04, OLIVE_DARK, sides=6)
    model.box((-0.13, 1.16, 0.18), (0.05, 0.12, 0.14), STEEL, bevel=0.008)
    return model


# --- Works and houses ---


def logs(model, start, end, count, radius, stack=(0, 1, 0), colors=(LOG, LOG_DARK), sides=7):
    """Logs one above the other, with lighter ends."""
    start, end, stack = Vector(start), Vector(end), Vector(stack)
    way = (end - start).normalized()
    for index in range(count):
        up = stack * (radius * 1.86 * index)
        model.rod(start + up, end + up, radius, colors[index % len(colors)], sides=sides, caps=False)
        for tip, out in ((start, -way), (end, way)):
            model.rod(tip + up, tip + up + out * 0.012, radius, LOG_END, sides=sides, thin=radius * 0.92)


def bunker():
    """Logs and earth under a deep cover of snow, with a slit to shoot from."""
    model = Model()
    mound = bmesh.new()
    rings = [(3.5, 0.0), (3.0, 0.55), (2.55, 1.2), (1.9, 1.72), (1.0, 1.98)]
    state = random.Random(8)
    sides = 18
    loops = []
    for radius, high in rings:
        loop = []
        for side in range(sides):
            angle = 2 * np.pi * side / sides
            far = radius * state.uniform(0.94, 1.05)
            z = np.sin(angle) * far * 0.86
            y = high * state.uniform(0.95, 1.05)
            # Cut off in front, where the logs are.
            loop.append(mound.verts.new((np.cos(angle) * far * 1.06, y, max(z, -1.62 + 0.18 * high))))
        loops.append(loop)
    for one, other in zip(loops, loops[1:]):
        for side in range(sides):
            mound.faces.new((one[side], other[side], other[(side + 1) % sides], one[(side + 1) % sides]))
    mound.faces.new(loops[-1][::-1])
    bmesh.ops.recalc_face_normals(mound, faces=mound.faces)
    model.add(mound, SNOW)
    for low, count in ((0.12, 3), (1.2, 2)):
        logs(model, (-2.3, low, -1.72), (2.3, low, -1.72), count, 0.13)
    for x in (-1.75, 1.75):
        logs(model, (x - 0.55, 0.85, -1.72), (x + 0.55, 0.85, -1.72), 2, 0.13)
    model.box((0, 0.98, -1.5), (2.5, 0.5, 0.35), DARK)
    model.rod((0.1, 0.98, -1.6), (0.1, 0.98, -2.05), 0.028, STEEL, sides=6)
    model.rod((0.1, 0.98, -1.6), (0.1, 0.98, -1.92), 0.05, STEEL, sides=8)
    for x in (-2.35, 2.35):
        for index in range(3):
            model.loft([((x, 0.13 + index * 0.24, -1.95 + index * 0.05), 0.02, 0.02), ((x, 0.13 + index * 0.24, -1.88 + index * 0.05), 0.3, 0.12), ((x, 0.13 + index * 0.24, -1.55), 0.3, 0.12)], CANVAS, sides=8)
    # Spruce branches hide the edge of the roof.
    model.box((0, 1.66, -1.62), (4.7, 0.16, 0.5), SNOW, about("X", 0.12), bevel=0.05)
    return model


def clods(model, state):
    """Earth that rolled away from a foxhole."""
    for _ in range(26):
        angle, far = state.uniform(0, 2 * np.pi), state.uniform(0.85, 1.9)
        clod = bmesh.new()
        bmesh.ops.create_icosphere(clod, subdivisions=1, radius=state.uniform(0.03, 0.085))
        for vertex in clod.verts:
            vertex.co *= state.uniform(0.7, 1.25)
        high = np.interp(far, (0.85, 1.1, 1.4, 1.9), (0.2, 0.26, 0.16, 0.0)) * (0.75 - 0.75 * np.sin(angle))
        model.add(clod, THROWN_EARTH if state.random() < 0.6 else EARTH, (np.cos(angle) * far * 1.12, high, np.sin(angle) * far))


def foxhole():
    """A hole for one man, 1.1 metres deep. The earth from it is heaped up in front, with snow over it and a log to
    rest a rifle on. The ground has to be cut away above it."""
    model = Model()
    state = random.Random(8)
    sides = 28
    # From far outside to the floor: how far from the middle, how high and what it is made of up to the next ring.
    rings = [(2.3, -0.05, SNOW), (1.7, 0.07, SNOW), (1.25, 0.24, SNOW), (0.98, 0.27, THROWN_EARTH), (0.74, 0.14, EARTH), (0.6, -0.15, EARTH), (0.55, -0.6, DEEP_EARTH), (0.5, -1.06, DEEP_EARTH), (0.25, -1.1, DEEPEST_EARTH)]
    loops = []
    for index, (radius, high, _) in enumerate(rings):
        loop = []
        for side in range(sides):
            angle = 2 * np.pi * side / sides
            ahead = -np.sin(angle)
            # More of it lies in front than behind, where the man climbs in.
            up = high * (0.75 + 0.75 * ahead) if high > 0 else high
            far = radius * (1 + state.uniform(-0.045, 0.045)) * (1.1 if index < 4 else 1.0)
            loop.append((np.cos(angle) * far * 1.12, up + state.uniform(-0.025, 0.025), np.sin(angle) * far))
        loops.append(loop)
    for (_, _, color), one, other in zip(rings, loops, loops[1:]):
        part = bmesh.new()
        corners = [[part.verts.new(place) for place in loop] for loop in (one, other)]
        for side in range(sides):
            after = (side + 1) % sides
            part.faces.new((corners[0][side], corners[1][side], corners[1][after], corners[0][after]))
        model.add(part, color, along=1, is_round=color not in (SNOW, THROWN_EARTH))
    floor = bmesh.new()
    floor.faces.new([floor.verts.new(place) for place in loops[-1][::-1]])
    model.add(floor, DEEPEST_EARTH)
    model.rod((-0.62, 0.43, -0.82), (0.6, 0.45, -0.86), 0.085, LOG, sides=10)
    for x, turned in ((-0.35, 0.5), (0.42, -0.3)):
        model.rod((x, 0.3, -0.5), (x + turned * 0.3, 0.36, -1.15), 0.045, LOG_DARK, sides=7, thin=0.03)
    clods(model, state)
    return model


def snow_on(part, deep, steepest=0.45):
    """Snow that lies on whatever of a part looks up. At its edge it dips below the surface."""
    snow = part.copy()
    for _ in range(4):
        bmesh.ops.smooth_vert(snow, verts=snow.verts[:], factor=0.5, use_axis_x=True, use_axis_y=True, use_axis_z=True)
    snow.normal_update()
    lies = {}
    for vertex in snow.verts:
        rough = noise.noise(vertex.co * 4.0) * 0.12
        part_of_it = min(max((vertex.normal.y + rough - steepest) / (1.0 - steepest), -0.4), 1.0)
        lies[vertex] = deep * (1.0 - (1.0 - part_of_it) ** 2)
    for vertex, high in lies.items():
        vertex.co.y += high
        if high < 0:
            vertex.co += vertex.normal * high
    hidden = [face for face in snow.faces if all(lies[vertex] < -0.25 * deep for vertex in face.verts)]
    bmesh.ops.delete(snow, geom=hidden, context="FACES")
    return snow


def boulder():
    """It reaches a metre from its middle, and two thirds of that up. The rest of it is in the ground."""
    model = Model()
    state = random.Random(21)
    stone = bmesh.new()
    bmesh.ops.create_icosphere(stone, subdivisions=5, radius=1.0)
    # Flat sides, as the ice has left them.
    cuts = [(Vector((state.uniform(-1, 1), state.uniform(-0.3, 1), state.uniform(-1, 1))).normalized(), state.uniform(0.66, 0.95)) for _ in range(16)]
    for vertex in stone.verts:
        for way, far in cuts:
            beyond = vertex.co.dot(way) - far
            if beyond > 0:
                vertex.co -= way * beyond * 0.85
        # Worn by the weather, with a few cracks.
        out = vertex.co.normalized()
        crack = max(0.0, 0.06 - abs(noise.noise(vertex.co * 1.7 + Vector((5, 2, 9))))) / 0.06
        vertex.co += out * (0.05 * noise.fractal(vertex.co * 2.5, 1.0, 2.0, 5) - 0.045 * crack)
    across = max(np.hypot(vertex.co.x, vertex.co.z) for vertex in stone.verts)
    high = max(vertex.co.y for vertex in stone.verts)
    for vertex in stone.verts:
        up = vertex.co.y / high
        vertex.co = Vector((vertex.co.x / across, up * (2 / 3) if up > 0 else up * 0.4, vertex.co.z / across))
    bmesh.ops.delete(stone, geom=[face for face in stone.faces if all(vertex.co.y < -0.25 for vertex in face.verts)], context="FACES")
    stone.normal_update()
    snow = snow_on(stone, 0.1)
    model.add(stone, GRANITE)
    model.add(snow, SNOW)
    return model


def bark_through(rings, sides, rough=0.012):
    """The bark of a trunk through rings of a middle, a radius and how far its roots spread there, across the z axis."""
    bark = bmesh.new()
    loops = []
    for middle, radius, roots in rings:
        loop = []
        for side in range(sides):
            angle = 2 * np.pi * side / sides
            out = Vector((np.cos(angle), np.sin(angle), 0))
            wide = radius * (1 + roots * max(0.0, np.sin(5 * angle + 0.6)) ** 2)
            place = Vector(middle) + out * wide
            loop.append(bark.verts.new(place + out * rough * noise.fractal(Vector((place.x * 14, place.y * 14, place.z * 3)), 1.0, 2.0, 3)))
        loops.append(loop)
    for one, other in zip(loops, loops[1:]):
        for side in range(sides):
            after = (side + 1) % sides
            bark.faces.new((one[side], one[after], other[after], other[side]))
    ends = bmesh.new()
    ends.faces.new([ends.verts.new(vertex.co) for vertex in loops[0][::-1]])
    ends.faces.new([ends.verts.new(vertex.co) for vertex in loops[-1]])
    return bark, ends


UPRIGHT = Matrix.Rotation(-np.pi / 2, 3, "X")


def stump():
    """Sawn off, with its roots in the ground and a cap of snow."""
    model = Model()
    rings = [((0, 0, high), radius, roots) for high, radius, roots in ((-0.14, 0.24, 1.1), (-0.04, 0.235, 0.9), (0.05, 0.225, 0.55), (0.14, 0.212, 0.25), (0.24, 0.205, 0.08), (0.34, 0.202, 0.0), (0.43, 0.2, 0.0))]
    bark, ends = bark_through(rings, 40, 0.02)
    model.add(bark, LOG_DARK, turned=UPRIGHT, along=2, is_round=True)
    model.add(ends, LOG_END, turned=UPRIGHT, along=2)
    cap = bmesh.new()
    bmesh.ops.create_icosphere(cap, subdivisions=4, radius=1.0)
    for vertex in cap.verts:
        low = vertex.co.y < 0
        wide = 0.205 + 0.015 * noise.noise(vertex.co * 2.0)
        vertex.co = Vector((vertex.co.x * wide, vertex.co.y * (0.015 if low else 0.11 + 0.03 * noise.noise(vertex.co * 1.5)), vertex.co.z * wide))
    model.add(cap, SNOW, at=(0.012, 0.43, -0.008))
    return model


def snag():
    """What is left of a trunk one metre wide that a shell has broken. Its splinters are light, because they are fresh."""
    model = Model()
    state = random.Random(31)
    rings = [((0, 0, high), radius, roots) for high, radius, roots in ((-0.6, 0.62, 0.8), (0.0, 0.56, 0.5), (0.5, 0.5, 0.1), (1.0, 0.47, 0.0), (1.45, 0.45, 0.0))]
    bark, ends = bark_through(rings, 24, 0.05)
    for vertex in bark.verts:
        if vertex.co.z > 1.3:
            vertex.co.z += state.uniform(-0.25, 0.3)
    model.add(bark, LOG_DARK, turned=UPRIGHT, along=2, is_round=True)
    ends.free()
    for _ in range(34):
        angle, far = state.uniform(0, 2 * np.pi), 0.4 * np.sqrt(state.random())
        foot = Vector((np.cos(angle) * far, 1.0, np.sin(angle) * far))
        lean = Vector((state.uniform(-0.12, 0.12), 1, state.uniform(-0.12, 0.12)))
        model.rod(foot, foot + lean * state.uniform(0.35, 1.3), state.uniform(0.07, 0.14), LOG_END, sides=4, thin=0.01)
    return model


def fallen_trunk():
    """Half a metre of it lies in the snow. It is stretched to the length it has, so it is two metres long."""
    model = Model()
    state = random.Random(12)
    along = np.linspace(-1, 1, 25)
    middle = lambda z: Vector((0.035 * np.sin(z * 2.6), 0.17 + 0.03 * np.sin(z * 1.7 + 0.5), 0))
    rings = [((*middle(z).xy, z), 0.2 - 0.025 * (z + 1), 0.35 * max(0.0, -0.8 - z) / 0.2) for z in along]
    bark, ends = bark_through(rings, 28, 0.02)
    snow = snow_on(bark, 0.07, 0.5)
    model.add(bark, LOG_DARK, along=2, is_round=True)
    model.add(ends, LOG_END, along=2)
    model.add(snow, SNOW, along=2)
    for _ in range(11):
        angle, at = state.uniform(0.0, np.pi), state.uniform(-0.55, 0.95)
        out = Vector((np.cos(angle), np.sin(angle), state.uniform(0.1, 0.5))).normalized()
        foot = middle(at) + Vector((0, 0, at)) + out * 0.13
        elbow = foot + out * state.uniform(0.1, 0.25)
        tip = elbow + (out + Vector([state.uniform(-0.4, 0.4) for _ in range(3)])) * state.uniform(0.05, 0.2)
        model.rod(foot, elbow, 0.02, LOG_DARK, sides=7, thin=0.014)
        model.rod(elbow, tip, 0.014, LOG_DARK, sides=7, thin=0.005)
    return model


def ruin():
    model = Model()
    pit = bmesh.new()
    state = random.Random(3)
    sides = 16
    loops = []
    for radius, high in ((3.5, 0.0), (2.9, 0.6), (2.1, 0.3), (0.9, 0.06)):
        loops.append([pit.verts.new((np.cos(2 * np.pi * side / sides) * radius * state.uniform(0.9, 1.1), max(high * state.uniform(0.5, 1.5), 0.0), np.sin(2 * np.pi * side / sides) * radius * 0.85 * state.uniform(0.9, 1.1))) for side in range(sides)])
    for one, other in zip(loops, loops[1:]):
        for side in range(sides):
            pit.faces.new((one[side], other[side], other[(side + 1) % sides], one[(side + 1) % sides]))
    pit.faces.new(loops[-1][::-1])
    bmesh.ops.recalc_face_normals(pit, faces=pit.faces)
    model.add(pit, EARTH)
    for _ in range(13):
        at = Vector((state.uniform(-2.2, 2.2), state.uniform(0.25, 0.75), state.uniform(-1.6, 1.6)))
        way = Vector((state.uniform(-1, 1), state.uniform(-0.45, 0.6), state.uniform(-1, 1))).normalized() * state.uniform(0.6, 1.7)
        model.rod(at - way, at + way, 0.12, BURNT if state.random() < 0.5 else LOG_DARK, sides=7)
    return model


def house():
    """A farmhouse of logs, 7 by 5 metres."""
    model = Model()
    radius, count = 0.14, 10
    for z in (-2.4, 2.4):
        logs(model, (-3.65, 0.3, z), (3.65, 0.3, z), count, radius, colors=(RED_PAINT, RED_PAINT_DARK), sides=6)
    for x in (-3.4, 3.4):
        logs(model, (x, 0.43, -2.65), (x, 0.43, 2.65), count, radius, colors=(RED_PAINT, RED_PAINT_DARK), sides=6)
    model.box((0, 0.1, 0), (6.9, 0.35, 4.9), CONCRETE)
    model.box((0, 1.6, 0), (6.75, 2.6, 4.75), DARK)
    wall, ridge, over = 2.95, 4.75, 0.55
    for x in (-3.4, 3.4):
        model.outline([(-2.55, wall - 0.12), (2.55, wall - 0.12), (0, ridge - 0.05)], 0.12, LOG, x=x)
    for side in (-1, 1):
        lies = np.arctan2(ridge - wall, 2.5)
        length = np.hypot(ridge - wall, 2.5) + over
        middle = Vector((0, (wall + ridge) / 2 - 0.1, side * (1.25 + over * 0.36)))
        out = Vector((0, np.cos(lies), side * np.sin(lies)))
        model.box(middle, (8.0, 0.1, length), LOG_DARK, about("X", side * lies))
        model.box(middle + out * 0.21, (8.1, 0.34, length + 0.06), SNOW, about("X", side * lies), bevel=0.1)
    model.box((1.4, 4.85, 0.35), (0.6, 1.1, 0.6), BRICK, bevel=0.02)
    model.box((1.4, 5.46, 0.35), (0.72, 0.16, 0.72), SNOW, bevel=0.05)
    places = [((x, 1.75, z), False) for x in (-2.0, 2.0) for z in (-2.56, 2.56)] + [((x, 1.75, z), True) for x in (-3.56, 3.56) for z in (-1.0, 1.0)]
    for at, on_the_end in places:
        turned = about("Y", np.pi / 2) if on_the_end else None
        model.box(at, (1.05, 1.15, 0.06), FRAME, turned, bevel=0.015)
        out = Vector((np.sign(at[0]), 0, 0)) if on_the_end else Vector((0, 0, np.sign(at[2])))
        for x in (-0.23, 0.23):
            for y in (-0.25, 0.25):
                aside = Vector((0, y, x)) if on_the_end else Vector((x, y, 0))
                model.box(Vector(at) + aside + out * 0.03, (0.38, 0.42, 0.02), GLASS, turned)
        model.box(Vector(at) + Vector((0, -0.62, 0)) + out * 0.05, (1.15, 0.07, 0.14), SNOW, turned, bevel=0.02)
    model.box((0, 1.25, -2.56), (1.0, 2.0, 0.08), LOG_DARK, bevel=0.015)
    model.box((0, 0.15, -3.0), (1.5, 0.22, 0.9), LOG, bevel=0.02)
    # Snow has drifted against the walls.
    for z, wide in ((2.95, 7.6), (-2.9, 2.2)):
        for x in ((0,) if wide > 3 else (-2.6, 2.6)):
            model.box((x, 0.12, z), (wide, 0.55, 1.1), SNOW, taper=(0.8, 0.25), bevel=0.1)
    return model


def crater():
    """A bowl one metre in radius with the earth from it heaped up around it, in the shape that `holes.rs` has. The
    ground has to be cut away above it."""
    model = Model()
    state = random.Random(5)
    sides = 52

    def high(part):
        return 0.54 * part * part - 0.42 if part < 1 else 0.12 * (1.35 - part) / 0.35

    # How far from the middle, and what it is made of up to the next ring.
    rings = [(1.6, EARTH), (1.3, EARTH), (1.15, THROWN_EARTH), (1.0, EARTH), (0.84, EARTH), (0.66, DEEP_EARTH), (0.45, DEEP_EARTH), (0.22, DEEPEST_EARTH)]
    loops = []
    for index, (radius, _) in enumerate(rings):
        loop = []
        for side in range(sides):
            angle = 2 * np.pi * side / sides
            way = Vector((np.cos(angle) * 2, np.sin(angle) * 2, index * 0.7))
            far = radius * (1 + 0.07 * noise.fractal(way, 1.0, 2.0, 4))
            up = high(radius) + 0.035 * noise.fractal(way * 2, 1.0, 2.0, 4)
            loop.append((np.cos(angle) * far, up, np.sin(angle) * far))
        loops.append(loop)
    for (_, color), one, other in zip(rings, loops, loops[1:]):
        part = bmesh.new()
        corners = [[part.verts.new(place) for place in loop] for loop in (one, other)]
        for side in range(sides):
            after = (side + 1) % sides
            part.faces.new((corners[0][side], corners[1][side], corners[1][after], corners[0][after]))
        model.add(part, color, along=1)
    floor = bmesh.new()
    floor.faces.new([floor.verts.new(place) for place in loops[-1][::-1]])
    model.add(floor, DEEPEST_EARTH)
    for _ in range(40):
        angle, far = state.uniform(0, 2 * np.pi), state.uniform(0.5, 1.6)
        clod = bmesh.new()
        bmesh.ops.create_icosphere(clod, subdivisions=1, radius=state.uniform(0.02, 0.07))
        for vertex in clod.verts:
            vertex.co *= state.uniform(0.7, 1.25)
        model.add(clod, THROWN_EARTH if state.random() < 0.5 else EARTH, (np.cos(angle) * far, max(high(far), 0.0 if far > 1 else -1.0) + 0.01, np.sin(angle) * far))
    return model


def blood():
    """A flat stain one metre in radius, with a few drops beside it."""
    model = Model()
    state = random.Random(11)
    for at, size, sides in (((0, 0), 0.8, 17), ((0.75, 0.4), 0.13, 7), ((-0.5, 0.78), 0.1, 6), ((0.2, -0.92), 0.08, 6)):
        part = bmesh.new()
        rim = [part.verts.new((at[0] + np.cos(-2 * np.pi * side / sides) * size * state.uniform(0.72, 1.2), 0.03, at[1] + np.sin(-2 * np.pi * side / sides) * size * state.uniform(0.72, 1.2))) for side in range(sides)]
        part.faces.new(rim)
        if next(iter(part.faces)).normal.y < 0 or True:
            part.normal_update()
            for face in part.faces:
                if face.normal.y < 0:
                    face.normal_flip()
        model.add(part, BLOOD)
    return model


# --- Weapons in the hands of the player ---


def butt(model, color=BIRCH, high=0.0):
    rings = [(0.17, -0.078, 0.019, 0.022), (0.23, -0.088, 0.017, 0.022), (0.28, -0.1, 0.019, 0.031), (0.36, -0.115, 0.021, 0.046), (0.48, -0.132, 0.021, 0.062)]
    model.loft([((0, y + high, z), wide, tall) for z, y, wide, tall in rings], color, sides=12, squared=0.8)
    model.loft([((0, -0.132 + high, 0.48), 0.0215, 0.063), ((0, -0.133 + high, 0.49), 0.02, 0.061)], STEEL, sides=12, squared=0.8)


def trigger(model):
    ring = [Vector((0, -0.098, 0.145)), Vector((0, -0.124, 0.135)), Vector((0, -0.132, 0.11)), Vector((0, -0.126, 0.083)), Vector((0, -0.1, 0.075))]
    for one, other in zip(ring, ring[1:]):
        model.rod(one, other, 0.0035, STEEL, sides=5)
    model.rod((0, -0.096, 0.105), (0, -0.121, 0.098), 0.0028, BRIGHT, sides=5)


def barrel(model, start, end, radius=0.0085, high=-0.045):
    model.rod((0, high, start), (0, high, end), radius, STEEL, sides=12, thin=radius * 0.86)
    model.rod((0, high, end + 0.001), (0, high, end - 0.0005), radius * 0.45, DARK, sides=8)


def sights(model, front):
    """A notch on a ramp behind, and a post in front. The game aims along them, so their places are exact."""
    model.box((0, -0.026, -0.03), (0.022, 0.014, 0.09), STEEL, bevel=0.002)
    model.box((0, -0.013, 0), (0.0164, 0.014, 0.004), STEEL)
    for side in (-1, 1):
        model.box((0.0064 * side, -0.003, 0), (0.0036, 0.008, 0.004), STEEL)
    model.box((0, -0.033, front), (0.018, 0.012, 0.022), STEEL, bevel=0.002)
    model.box((0, -0.015, front), (0.0028, 0.03, 0.008), STEEL)


def hood(model, front):
    count = 10
    ring = [Vector((np.cos(a) * 0.0125, 0.0 + np.sin(a) * 0.0125, front)) for a in np.linspace(-0.9, np.pi + 0.9, count)]
    for one, other in zip(ring, ring[1:]):
        model.box((one + other) / 2, ((other - one).length * 1.1, 0.0016, 0.02), STEEL, about("Z", np.arctan2(other.y - one.y, other.x - one.x)))


def hands(model, left=-0.2):
    """In mittens, with the sleeves of a snowsuit."""
    model.loft([((-0.004, -0.098, left + 0.055), 0.03, 0.02), ((-0.006, -0.105, left + 0.03), 0.041, 0.03), ((-0.004, -0.106, left - 0.02), 0.042, 0.03), ((0, -0.1, left - 0.055), 0.034, 0.022)], MITTEN, sides=10)
    model.rod((-0.034, -0.08, left + 0.035), (-0.036, -0.052, left - 0.03), 0.014, MITTEN, sides=8, thin=0.012)
    model.rod((-0.02, -0.115, left + 0.02), (-0.055, -0.165, left + 0.1), 0.034, MITTEN, sides=10, thin=0.038)
    model.rod((-0.045, -0.15, left + 0.075), (-0.14, -0.32, left + 0.3), 0.047, SLEEVE, sides=12, thin=0.066)
    model.rod((-0.044, -0.148, left + 0.073), (-0.053, -0.164, left + 0.094), 0.051, SLEEVE, sides=12, thin=0.052)
    model.loft([((0.004, -0.1, 0.145), 0.03, 0.028), ((0.006, -0.106, 0.175), 0.036, 0.042), ((0.006, -0.112, 0.22), 0.034, 0.042), ((0.012, -0.122, 0.25), 0.028, 0.034)], MITTEN, sides=10)
    model.rod((-0.022, -0.078, 0.2), (-0.026, -0.082, 0.14), 0.012, MITTEN, sides=8, thin=0.011)
    model.rod((0.026, -0.11, 0.15), (0.012, -0.116, 0.105), 0.0115, MITTEN, sides=8, thin=0.01)
    model.rod((0.016, -0.13, 0.225), (0.06, -0.185, 0.31), 0.034, MITTEN, sides=10, thin=0.038)
    model.rod((0.05, -0.17, 0.29), (0.15, -0.32, 0.52), 0.047, SLEEVE, sides=12, thin=0.066)
    model.rod((0.049, -0.168, 0.288), (0.059, -0.184, 0.312), 0.051, SLEEVE, sides=12, thin=0.052)


def bolt_action(front):
    model = Model()
    butt(model)
    model.loft([((0, -0.077, 0.21), 0.019, 0.022), ((0, -0.076, 0.16), 0.022, 0.023), ((0, -0.075, 0.0), 0.022, 0.023), ((0, -0.073, -0.06), 0.0215, 0.022)], BIRCH, sides=12, squared=0.75)
    model.loft([((0, -0.045, 0.14), 0.013, 0.012), ((0, -0.045, 0.02), 0.016, 0.0135), ((0, -0.045, -0.05), 0.0165, 0.014)], STEEL, sides=12)
    model.box((0, -0.12, 0.022), (0.02, 0.066, 0.072), STEEL, about("X", 0.12), bevel=0.004)
    trigger(model)
    model.loft([((0, -0.072, -0.05), 0.0215, 0.021), ((0, -0.07, -0.28), 0.02, 0.02), ((0, -0.068, -0.48), 0.0165, 0.0175)], BIRCH, sides=12, squared=0.75)
    model.loft([((0, -0.047, -0.075), 0.0165, 0.014), ((0, -0.047, -0.44), 0.0145, 0.013)], DARK_BIRCH, sides=12)
    for z in (-0.33, -0.475):
        model.loft([((0, -0.06, z - 0.008), 0.0205, 0.0285), ((0, -0.06, z + 0.008), 0.0205, 0.0285)], STEEL, sides=12, squared=0.8)
    barrel(model, -0.44, front - 0.06)
    model.rod((0, -0.066, -0.48), (0, -0.066, front - 0.03), 0.003, BRIGHT, sides=6)
    sights(model, front)
    return model


def m27():
    model = bolt_action(-0.62)
    for side in (-1, 1):
        # The ears beside the front sight, which gave the rifle its name: the spitz.
        model.box((0.0105 * side, -0.014, -0.62), (0.003, 0.034, 0.016), STEEL)
        model.box((0.0125 * side, 0.007, -0.62), (0.003, 0.012, 0.012), STEEL)
    hands(model)
    return model


def mosin():
    model = bolt_action(-0.74)
    hood(model, -0.74)
    hands(model)
    return model


def svt38():
    model = Model()
    butt(model)
    model.loft([((0, -0.077, 0.21), 0.019, 0.022), ((0, -0.075, 0.1), 0.0225, 0.023), ((0, -0.072, -0.08), 0.022, 0.023), ((0, -0.068, -0.34), 0.02, 0.022)], BIRCH, sides=12, squared=0.75)
    model.loft([((0, -0.043, 0.17), 0.013, 0.012), ((0, -0.043, 0.1), 0.0165, 0.0155), ((0, -0.043, -0.07), 0.017, 0.016)], STEEL, sides=12, squared=0.85)
    model.box((0, -0.147, 0.0), (0.022, 0.12, 0.072), STEEL, about("X", 0.1), bevel=0.004)
    trigger(model)
    model.loft([((0, -0.054, -0.34), 0.0185, 0.02), ((0, -0.052, -0.5), 0.0155, 0.0165)], STEEL, sides=12, squared=0.85)
    for hole in range(4):
        model.rod((-0.0186, -0.05, -0.365 - hole * 0.037), (0.0186, -0.05, -0.365 - hole * 0.037), 0.006, DARK, sides=8)
    barrel(model, -0.48, -0.78)
    model.rod((0, -0.045, -0.71), (0, -0.045, -0.785), 0.0125, STEEL, sides=10)
    for slot in range(4):
        model.box((0, -0.045, -0.722 - slot * 0.015), (0.0258, 0.008, 0.005), DARK)
    sights(model, -0.62)
    hood(model, -0.62)
    hands(model)
    return model


def suomi():
    model = Model()
    butt(model)
    model.loft([((0, -0.08, 0.21), 0.02, 0.022), ((0, -0.085, 0.1), 0.023, 0.023), ((0, -0.083, -0.12), 0.021, 0.021)], BIRCH, sides=12, squared=0.75)
    model.rod((0, -0.045, 0.22), (0, -0.045, -0.1), 0.018, STEEL, sides=14)
    model.rod((0, -0.045, 0.255), (0, -0.045, 0.215), 0.0155, BRIGHT, sides=14)
    trigger(model)
    model.rod((0, -0.045, -0.1), (0, -0.045, -0.4), 0.0178, STEEL, sides=14)
    for slot in range(4):
        for angle in (0, np.pi / 3, -np.pi / 3):
            model.box((0, -0.045, -0.15 - slot * 0.065), (0.0364, 0.009, 0.042), DARK, about("Z", angle))
    model.rod((0, -0.165, -0.055), (0, -0.165, -0.105), 0.07, STEEL, sides=20)
    model.rod((0, -0.165, -0.05), (0, -0.165, -0.11), 0.05, BRIGHT, sides=16)
    model.box((0, -0.095, -0.08), (0.028, 0.05, 0.045), STEEL, bevel=0.004)
    barrel(model, -0.39, -0.42, 0.008)
    sights(model, -0.38)
    hands(model, left=-0.03)
    return model


def lahti_saloranta():
    model = Model()
    butt(model)
    model.box((0, -0.058, 0.04), (0.042, 0.058, 0.32), STEEL, bevel=0.008)
    model.box((0, -0.15, -0.03), (0.025, 0.14, 0.08), STEEL, about("X", 0.08), bevel=0.004)
    trigger(model)
    model.rod((0, -0.055, -0.12), (0, -0.055, -0.5), 0.0205, STEEL, sides=14)
    for ring in range(6):
        model.rod((0, -0.055, -0.17 - ring * 0.055), (0, -0.055, -0.178 - ring * 0.055), 0.0235, BRIGHT, sides=14)
    barrel(model, -0.48, -0.72, high=-0.05)
    model.rod((0, -0.05, -0.69), (0, -0.05, -0.74), 0.0125, STEEL, sides=10, thin=0.017)
    two_legs(model, -0.5)
    sights(model, -0.64)
    hands(model)
    return model


def degtyarev():
    model = Model()
    butt(model)
    model.box((0, -0.078, 0.05), (0.046, 0.045, 0.3), STEEL, bevel=0.006)
    trigger(model)
    model.rod((0, -0.022, -0.12), (0, -0.046, -0.12), 0.13, STEEL, sides=28, thin=0.137)
    model.rod((0, -0.0205, -0.12), (0, -0.024, -0.12), 0.035, BRIGHT, sides=16)
    model.rod((0, -0.075, -0.1), (0, -0.075, -0.53), 0.0215, STEEL, sides=14)
    for slot in range(4):
        model.box((0, -0.072, -0.26 - slot * 0.075), (0.0436, 0.012, 0.05), DARK)
    barrel(model, -0.52, -0.72)
    model.rod((0, -0.045, -0.7), (0, -0.045, -0.79), 0.011, STEEL, sides=12, thin=0.021)
    two_legs(model, -0.54)
    sights(model, -0.66)
    hands(model)
    return model


def two_legs(model, at):
    for side in (-1, 1):
        model.rod((0.01 * side, -0.075, at), (0.1 * side, -0.29, at - 0.01), 0.006, STEEL, sides=6)
        model.box((0.1 * side, -0.292, at - 0.01), (0.03, 0.008, 0.03), STEEL)


def rifle_bolt():
    model = Model()
    model.rod((0, 0, -0.06), (0, 0, 0.06), 0.009, BRIGHT, sides=12)
    model.rod((0, 0, 0.055), (0, 0, 0.083), 0.0115, STEEL, sides=12)
    model.rod((0, 0, -0.01), (0.054, 0, -0.01), 0.0045, BRIGHT, sides=8)
    ball = bmesh.new()
    bmesh.ops.create_icosphere(ball, subdivisions=2, radius=0.0085)
    model.add(ball, BRIGHT, (0.057, 0, -0.01))
    return model


def rifle_clip():
    model = Model()
    for index in range(5):
        y = index * 0.0125
        model.rod((0, y, 0.026), (0, y, -0.02), 0.0059, BRASS, sides=10)
        model.rod((0, y, -0.02), (0, y, -0.028), 0.0059, BRASS, sides=10, thin=0.0042)
        model.rod((0, y, -0.028), (0, y, -0.05), 0.0039, BRIGHT, sides=8, thin=0.001)
    model.box((0, 0.025, 0.026), (0.0135, 0.066, 0.003), STEEL)
    return model


def main():
    wanted = sys.argv[1:]
    standing = {
        "t26_hull": (t26_hull, 0.12), "t26_turret": (t26_turret, 0.12), "t28_hull": (t28_hull, 0.12), "t28_turret": (t28_turret, 0.12),
        "truck_white": (lambda: truck(WHITE), 0.4), "truck_green": (lambda: truck(OLIVE), 0.4),
        "sled_finnish": (lambda: sled(WHITE, SLEEVE), 0.25), "sled_soviet": (lambda: sled(CANVAS, EARTH), 0.25),
        "tank_gun": (tank_gun, 0.3), "bunker": (bunker, 0.8), "ruin": (ruin, 0.1), "foxhole": (foxhole, 0.0), "boulder": (boulder, 0.0), "stump": (stump, 0.0), "snag": (snag, 0.0), "fallen_trunk": (fallen_trunk, 0.0), "house": (house, 0.75),
        "crater": (crater, 0.0), "blood": (blood, 0.0),
    }
    for name, (build, snow) in standing.items():
        if wanted and name not in wanted:
            continue
        build().write(name, snow=snow, on_the_ground=name not in ("crater", "blood", "foxhole"))
        if name.startswith("t2"):
            build().write(name + "_wreck", repaint=burnt)
    flying = {
        "bomber_finnish": lambda: bomber(OLIVE_DARK, GREY_BELOW), "bomber_soviet": lambda: bomber(OLIVE, BLUE_BELOW),
        "fighter_finnish": lambda: fighter(OLIVE_DARK, GREY_BELOW), "bomb": bomb,
    }
    for name, build in flying.items():
        if not wanted or name in wanted:
            build().write(name, on_the_ground=False, shade=0.5)
    held = {"m27": m27, "mosin": mosin, "svt38": svt38, "suomi": suomi, "lahti_saloranta": lahti_saloranta, "degtyarev": degtyarev, "rifle_bolt": rifle_bolt, "rifle_clip": rifle_clip}
    for name, build in held.items():
        if not wanted or name in wanted:
            build().write(name, sees=0.05, on_the_ground=False, shade=0.7)


if __name__ == "__main__":
    main()
