"""Builds what the player sees closest of all, and writes it to game/models/*.glb: their hands, and the rifle M/27.

Everything in here follows models.py. A hand is a few bones with flesh around them, grown together into one skin.
Each hand holds something at its origin, and its wrist is at WRISTS, where the arm in the sleeve begins.
"""

import sys

import bpy  # First, because it brings bmesh and mathutils along.
import bmesh
import numpy as np
from mathutils import Matrix, Vector

import models
from models import BIRCH, BRIGHT, DARK, DARK_BIRCH, MITTEN, SKIN, SLEEVE, STEEL, Model, barrel

KNITTED = (0.47, 0.45, 0.41)
NAIL = (0.80, 0.64, 0.55)
models.PAINTS.update({KNITTED: "cloth", NAIL: "plain"})

# Where each hand is thickest, and where its wrist is: first_person's Hands has the same places.
WRISTS = {"left": (-0.03, -0.046, 0.085), "right": (0.046, -0.042, 0.095), "works": (0.05, -0.045, 0.12)}


def grown_together(parts, fine, smooth, faces):
    """One skin around all of these."""
    mesh = bmesh.new()
    for part in parts:
        part_mesh = bpy.data.meshes.new("part")
        part.to_mesh(part_mesh)
        mesh.from_mesh(part_mesh)
        bpy.data.meshes.remove(part_mesh)
        part.free()
    data = bpy.data.meshes.new("skin")
    mesh.to_mesh(data)
    thing = bpy.data.objects.new("skin", data)
    bpy.context.scene.collection.objects.link(thing)
    remesh = thing.modifiers.new("remesh", "REMESH")
    remesh.mode, remesh.voxel_size = "VOXEL", fine
    soft = thing.modifiers.new("soft", "SMOOTH")
    soft.factor, soft.iterations = 0.5, smooth
    bpy.context.view_layer.update()
    count = len(thing.evaluated_get(bpy.context.evaluated_depsgraph_get()).data.polygons) * 2
    fewer = thing.modifiers.new("fewer", "DECIMATE")
    fewer.ratio = min(1.0, faces / count)
    bpy.context.view_layer.update()
    skin = bmesh.new()
    skin.from_mesh(thing.evaluated_get(bpy.context.evaluated_depsgraph_get()).data)
    bpy.data.objects.remove(thing)
    return skin


def ball(at, size, turned=None):
    part = bmesh.new()
    bmesh.ops.create_icosphere(part, subdivisions=3, radius=1.0)
    place = Matrix.Translation(at) @ (turned.to_4x4() if turned else Matrix()) @ Matrix.Diagonal((*size, 1.0))
    bmesh.ops.transform(part, matrix=place, verts=part.verts)
    return part


def bones(points, thick):
    """Flesh around a line of bones, as thick as this at each joint."""
    parts = []
    for (one, other), (wide, thin) in zip(zip(points, points[1:]), zip(thick, thick[1:])):
        one, other = Vector(one), Vector(other)
        way = other - one
        part = bmesh.new()
        bmesh.ops.create_cone(part, cap_ends=True, segments=16, radius1=wide, radius2=thin, depth=way.length)
        turned = Vector((0, 0, 1)).rotation_difference(way).to_matrix().to_4x4()
        bmesh.ops.transform(part, matrix=Matrix.Translation((one + other) / 2) @ turned, verts=part.verts)
        parts.append(part)
    return parts + [ball(point, (wide,) * 3) for point, wide in zip(points, thick)]


# The bones of each hand as it holds something: the palm as balls, the fingers from the index on, then the thumb.
def left():
    """Under the stock, which lies in the palm. The fingers come up on its right and the thumb on its left."""
    palm = [((-0.002, -0.034, 0.0), (0.036, 0.017, 0.045)), ((-0.014, -0.036, 0.034), (0.03, 0.02, 0.034))]
    fingers = []
    for finger, (z, long) in enumerate([(-0.037, 1.0), (-0.014, 1.08), (0.009, 1.0), (0.031, 0.85)]):
        fingers.append([(0.014, -0.038, z), (0.031, -0.03, z - 0.001), (0.0335, -0.03 + 0.027 * long, z - 0.004), (0.0285, -0.03 + 0.046 * long, z - 0.008)])
    thumb = [(-0.022, -0.036, 0.04), (-0.037, -0.022, 0.018), (-0.0335, 0.004, -0.002), (-0.029, 0.02, -0.018)]
    return palm, fingers, thumb, "left"


def right():
    """Around the neck of the stock, with the index finger at the trigger and the thumb across the top."""
    palm = [((0.031, -0.014, 0.022), (0.017, 0.033, 0.036)), ((0.034, -0.026, 0.05), (0.021, 0.027, 0.034))]
    fingers = [[(0.034, 0.004, -0.012), (0.029, -0.008, -0.048), (0.018, -0.02, -0.078), (0.003, -0.021, -0.094)]]
    for finger, (z, long) in enumerate([(-0.022, 1.0), (-0.001, 1.0), (0.02, 0.85)]):
        fingers.append([(0.034, -0.016, z + 0.006), (0.02, -0.037, z), (-0.008 * long, -0.0385, z - 0.005), (-0.0285 * long, -0.02, z - 0.006)])
    thumb = [(0.03, -0.004, 0.056), (0.019, 0.026, 0.054), (-0.007, 0.032, 0.041), (-0.027, 0.016, 0.022)]
    return palm, fingers, thumb, "right"


def works():
    """Holds the knob of the bolt between the thumb and the index finger."""
    palm = [((0.037, -0.006, 0.062), (0.04, 0.018, 0.034)), ((0.04, -0.022, 0.082), (0.032, 0.024, 0.032))]
    fingers = []
    for finger, long in enumerate([1.0, 1.05, 0.98, 0.8]):
        x = 0.004 + 0.0205 * finger
        down = -0.003 * finger
        curled = 0.008 * min(finger, 1)
        fingers.append([(x + 0.006, 0.004 + down, 0.045), (x + 0.003, 0.021 + down, 0.012 * long), (x, 0.013 + down - curled, -0.012 * long), (x - 0.001, -0.006 + down - curled, -0.014 + curled)])
    thumb = [(0.014, -0.022, 0.07), (-0.004, -0.024, 0.042), (-0.006, -0.02, 0.018), (-0.001, -0.014, 0.002)]
    return palm, fingers, thumb, "works"


def bare(palm, fingers, thumb, which):
    model = Model()
    parts = [ball(*it) for it in palm]
    for finger in fingers:
        parts += bones(finger, (0.0105, 0.0094, 0.0082, 0.0068))
    parts += bones(thumb, (0.0145, 0.0118, 0.0102, 0.0084))
    middle = Vector(palm[1][0])
    parts += bones([middle, Vector(WRISTS[which]), Vector(WRISTS[which]) * 1.35 - middle * 0.35], (0.025, 0.024, 0.024))
    model.add(grown_together(parts, 0.0013, 3, 9000), SKIN)
    return model


def mitten(palm, fingers, thumb, which):
    """The index finger has its own room, so that it reaches the trigger."""
    model = Model()
    parts = [ball(at, [it + 0.005 for it in size]) for at, size in palm]
    for index, finger in enumerate(fingers):
        thick = (0.0145, 0.0135, 0.0125, 0.0115)
        parts += bones(finger, thick)
        if index > 1:
            # No gaps between the three that are together.
            parts += bones([(Vector(one) + Vector(other)) / 2 for one, other in zip(finger, fingers[index - 1])], thick)
    parts += bones(thumb, (0.0175, 0.0155, 0.014, 0.0122))
    middle, wrist = Vector(palm[1][0]), Vector(WRISTS[which])
    parts += bones([middle, wrist], (0.03, 0.029))
    model.add(grown_together(parts, 0.0018, 9, 7000), MITTEN)
    # A knitted cuff, in ribs.
    way = (wrist - middle).normalized()
    for rib in range(9):
        at = middle + way * (0.022 + rib * 0.0062)
        thick = 0.0315 + 0.0012 * np.sin(rib * 1.9)
        model.rod(at - way * 0.0034, at + way * 0.0034, thick, KNITTED, sides=28, thin=thick * 0.985)
    return model


def sleeve():
    """From the wrist along z to the elbow, in folds."""
    random = np.random.default_rng(3)
    mesh = bmesh.new()
    sides, rings = 36, 54
    loops = []
    for ring in range(rings):
        far = ring / (rings - 1)
        folds = 0.0035 * np.sin(far * 46 + 1.5 * np.sin(far * 9)) * (0.35 + 0.65 * abs(np.sin(far * 7)))
        loop = []
        for side in range(sides):
            angle = 2 * np.pi * side / sides
            wide = 0.039 + 0.026 * far + folds * (1 + 0.7 * np.sin(angle + 5 * far)) + 0.002 * np.sin(3 * angle + far * 20) + random.normal(0, 0.0003)
            if ring < 3:
                wide = 0.041 + 0.002 * (ring == 1)
            loop.append(mesh.verts.new((np.cos(angle) * wide, np.sin(angle) * wide * 0.94, 0.0 + 0.36 * far)))
        loops.append(loop)
    for one, other in zip(loops, loops[1:]):
        for side in range(sides):
            mesh.faces.new((one[side], one[(side + 1) % sides], other[(side + 1) % sides], other[side]))
    # The hem goes inwards, so that nobody sees that it is empty.
    inside = [mesh.verts.new((vertex.co.x * 0.7, vertex.co.y * 0.7, 0.012)) for vertex in loops[0]]
    for side in range(sides):
        mesh.faces.new((loops[0][(side + 1) % sides], loops[0][side], inside[side], inside[(side + 1) % sides]))
    bmesh.ops.recalc_face_normals(mesh, faces=mesh.faces)
    model = Model()
    model.add(mesh, SLEEVE, along=2, is_round=True)
    return model


# --- The rifle M/27 ---


def along(model, rings, color, sides=28, squared=0.8):
    """Like a loft, with soft ways between its rings, which are z, the middle's y, half the width and half the height."""
    rings = np.array(sorted(rings))
    at = np.concatenate([np.linspace(one, other, 6, endpoint=False) for one, other in zip(rings[:-1, 0], rings[1:, 0])] + [rings[-1:, 0]])
    y, wide, high = (np.interp(at, rings[:, 0], rings[:, column]) for column in (1, 2, 3))
    for values in (y, wide, high):
        values[1:-1] = (values[:-2] + 2 * values[1:-1] + values[2:]) / 4
    model.loft([((0, y[i], at[i]), wide[i], high[i]) for i in range(len(at))], color, sides=sides, squared=squared)


def screw(model, at, side):
    """Across the rifle, with a slot in its head."""
    x, y, z = at
    model.rod((x, y, z), (x + 0.0016 * side, y, z), 0.0048, STEEL, sides=18, thin=0.0042)
    model.box((x + 0.0016 * side, y, z), (0.0006, 0.0012, 0.0078), DARK)


def bent(model, points, wide, thick, color):
    """A strip of steel bent along these points, which are z and y."""
    points = [Vector(point) for point in points]
    up, down = [], []
    for index, point in enumerate(points):
        way = (points[min(index + 1, len(points) - 1)] - points[max(index - 1, 0)]).normalized()
        across = Vector((-way.y, way.x)) * thick / 2
        up.append(point + across)
        down.append(point - across)
    for index in range(len(points) - 1):
        model.outline([up[index], up[index + 1], down[index + 1], down[index]], wide, color)


def arc(middle, radius, start, end, count):
    return [(middle[0] + radius[0] * np.cos(a), middle[1] + radius[1] * np.sin(a)) for a in np.linspace(start, end, count)]


def sights(model, front):
    """The places of the notch and the post are those of models.sights, because the game aims along them."""
    model.outline([(0.02, -0.032), (0.02, -0.0235), (-0.004, -0.0215), (-0.08, -0.0285), (-0.086, -0.036)], 0.0205, STEEL, bevel=0.0012)
    # The leaf with its slide, and the plate with the notch.
    model.outline([(0.004, -0.0195), (0.004, -0.0165), (-0.074, -0.0265), (-0.074, -0.0285)], 0.0135, BRIGHT, bevel=0.0005)
    model.box((0, -0.0215, -0.033), (0.0195, 0.0062, 0.011), STEEL, bevel=0.001)
    for side in (-1, 1):
        model.rod((0.0092 * side, -0.0215, -0.033), (0.0122 * side, -0.0215, -0.033), 0.0036, STEEL, sides=14)
    model.box((0, -0.0125, 0), (0.0164, 0.013, 0.0032), STEEL)
    for side in (-1, 1):
        model.box((0.0064 * side, -0.003, 0), (0.0036, 0.008, 0.0032), STEEL)
    for mark in range(9):
        model.box((-0.0045, -0.0178 - 0.00125 * mark, -0.006 - 0.0085 * mark), (0.0035, 0.0004, 0.0006), DARK)
    model.box((0, -0.033, front), (0.018, 0.012, 0.022), STEEL, bevel=0.002)
    model.box((0, -0.015, front), (0.0028, 0.03, 0.006), STEEL)


def m27():
    front = -0.62
    model = Model()
    # The stock, in one piece from the butt to the cap.
    along(model, [
        (0.478, -0.132, 0.0205, 0.0615), (0.42, -0.124, 0.0208, 0.054), (0.35, -0.113, 0.0205, 0.044), (0.29, -0.101, 0.0192, 0.032),
        (0.245, -0.091, 0.0178, 0.0235), (0.2, -0.081, 0.0182, 0.0212), (0.165, -0.0775, 0.0205, 0.0222), (0.12, -0.0765, 0.022, 0.0228),
        (0.0, -0.0755, 0.0222, 0.0228), (-0.06, -0.0735, 0.0215, 0.0222), (-0.2, -0.071, 0.0202, 0.0205), (-0.34, -0.0695, 0.019, 0.019), (-0.475, -0.068, 0.0168, 0.0175),
    ], BIRCH)
    # Where the left hand holds it, a groove on each side.
    for side in (-1, 1):
        model.loft([((0.0206 * side, -0.0665, z), 0.0011, high) for z, high in ((-0.1, 0.0006), (-0.115, 0.0034), (-0.24, 0.0034), (-0.255, 0.0006))], DARK_BIRCH, sides=10)
    model.loft([((0, -0.132, 0.4785), 0.0208, 0.062), ((0, -0.132, 0.482), 0.0208, 0.062), ((0, -0.1325, 0.4845), 0.0192, 0.0605)], STEEL, sides=28, squared=0.8)
    for y in (-0.09, -0.172):
        model.rod((0, y, 0.484), (0, y, 0.4856), 0.0046, STEEL, sides=16)
    # The receiver: a ring in front, a trough that shows the bolt, and a split bridge behind.
    along(model, [(-0.056, -0.045, 0.0148, 0.0142), (-0.048, -0.045, 0.0168, 0.0162), (0.022, -0.045, 0.0168, 0.0162)], STEEL, squared=1.0)
    model.box((0, -0.0305, -0.014), (0.0145, 0.003, 0.055), STEEL, bevel=0.001)
    along(model, [(0.02, -0.0565, 0.0168, 0.0085), (0.14, -0.0565, 0.0165, 0.0085)], STEEL)
    for side in (-1, 1):
        model.box((0.0146 * side, -0.0475, 0.08), (0.0044, 0.018 if side < 0 else 0.011, 0.118), STEEL, bevel=0.0012)
        # The bridge, and the guides for the clip in front of it.
        model.box((0.0128 * side, -0.0385, 0.15), (0.0078, 0.023, 0.03), STEEL, bevel=0.0022)
        model.box((0.0118 * side, -0.026, 0.136), (0.0034, 0.0085, 0.006), STEEL, bevel=0.0008)
    along(model, [(0.16, -0.0565, 0.0155, 0.007), (0.185, -0.0585, 0.0125, 0.0045), (0.222, -0.0655, 0.0078, 0.0028)], STEEL)
    model.rod((0, -0.0615, 0.206), (0, -0.0594, 0.206), 0.0052, BRIGHT, sides=18)
    model.box((0, -0.0594, 0.206), (0.0088, 0.0006, 0.0012), DARK)
    screw(model, (0.0212, -0.064, 0.128), 1)
    # The magazine, its floor plate, and the guard in one strip with it.
    model.outline([(0.062, -0.094), (0.0645, -0.128), (0.056, -0.1445), (0.004, -0.1585), (-0.012, -0.154), (-0.0155, -0.094)], 0.0186, STEEL, bevel=0.0018)
    model.outline([(0.061, -0.1455), (0.058, -0.1475), (0.003, -0.1617), (-0.0135, -0.1565), (-0.012, -0.153), (0.004, -0.158)], 0.0162, STEEL, bevel=0.0006)
    for side in (-1, 1):
        model.outline([(0.05, -0.104), (0.052, -0.126), (0.005, -0.1385), (-0.005, -0.104)], 0.0009, BRIGHT, x=0.0094 * side)
    model.outline([(0.2, -0.1005), (0.2, -0.1035), (-0.034, -0.0995), (-0.034, -0.0965)], 0.0168, STEEL, bevel=0.0008)
    bent(model, arc((0.11, -0.101), (0.0375, 0.0325), np.pi, 2 * np.pi, 22), 0.0115, 0.0026, STEEL)
    bent(model, [(0.1115, -0.099), (0.1135, -0.106), (0.112, -0.113), (0.1075, -0.119), (0.1015, -0.123)], 0.0062, 0.0034, BRIGHT)
    # The hand guard over the barrel, the bands and the cap.
    along(model, [(-0.088, -0.048, 0.0168, 0.0148), (-0.2, -0.0485, 0.0158, 0.0138), (-0.44, -0.049, 0.0146, 0.0128)], DARK_BIRCH, squared=1.0)
    for z, wide in ((-0.315, 0.0115), (-0.462, 0.019)):
        for edge in (-1, 1):
            model.loft([((0, -0.0595, z + wide / 2 * edge - 0.0008), 0.0212, 0.0298), ((0, -0.0595, z + wide / 2 * edge + 0.0008), 0.0212, 0.0298)], STEEL, sides=28, squared=0.82)
        model.loft([((0, -0.0595, z - wide / 2), 0.0206, 0.0292), ((0, -0.0595, z + wide / 2), 0.0206, 0.0292)], STEEL, sides=28, squared=0.82)
        for side in (-1, 1):
            screw(model, (0.0204 * side, -0.082, z), side)
        model.rod((-0.02, -0.0905, z), (0.02, -0.0905, z), 0.0034, STEEL, sides=14)
    # The cap opens on a hinge, and holds the bayonet.
    along(model, [(-0.47, -0.0605, 0.0182, 0.0262), (-0.488, -0.0595, 0.0172, 0.0245), (-0.497, -0.057, 0.0138, 0.0195)], STEEL, squared=0.85)
    model.rod((-0.0115, -0.0325, -0.474), (0.0115, -0.0325, -0.474), 0.0032, BRIGHT, sides=14)
    model.box((0, -0.0845, -0.492), (0.0088, 0.0085, 0.024), STEEL, bevel=0.0012)
    barrel(model, -0.05, front - 0.06, radius=0.0094)
    model.rod((0, -0.045, front - 0.0605), (0, -0.045, front - 0.062), 0.0079, BRIGHT, sides=24, thin=0.0062)
    sights(model, front)
    # The ears beside the front sight, which gave the rifle its name: the spitz.
    model.rod((0, -0.045, front - 0.014), (0, -0.045, front + 0.014), 0.0118, STEEL, sides=24)
    for side in (-1, 1):
        ear = [(front + 0.0095, -0.034), (front + 0.0085, -0.004), (front + 0.005, 0.0095), (front, 0.0125), (front - 0.005, 0.0095), (front - 0.0085, -0.004), (front - 0.0095, -0.034)]
        model.outline(ear, 0.0026, STEEL, x=0.0112 * side, bevel=0.0005)
    return model


def rifle_bolt():
    """Its origin is where the handle turns, and it points along -z."""
    model = Model()
    model.rod((0, 0, -0.082), (0, 0, 0.022), 0.0088, BRIGHT, sides=28)
    model.rod((0, 0, -0.098), (0, 0, -0.083), 0.0094, BRIGHT, sides=28, thin=0.0092)
    for z in (-0.084, -0.0825):
        model.rod((0, 0, z - 0.0004), (0, 0, z + 0.0004), 0.0097, STEEL, sides=28)
    # The rib that the handle grows out of.
    model.box((0.0086, 0.0, -0.036), (0.0062, 0.0092, 0.072), BRIGHT, bevel=0.0014)
    model.rod((0.006, 0, -0.01), (0.05, 0, -0.01), 0.0062, BRIGHT, sides=20, thin=0.0046)
    knob = bmesh.new()
    bmesh.ops.create_uvsphere(knob, u_segments=24, v_segments=14, radius=0.0092)
    model.add(knob, BRIGHT, (0.057, 0, -0.01))
    # The cocking piece, with a groove and a knurled ring.
    model.rod((0, 0, 0.022), (0, 0, 0.052), 0.0092, STEEL, sides=28)
    model.box((0, 0.0092, 0.04), (0.0062, 0.0052, 0.034), STEEL, bevel=0.0009)
    model.rod((0, 0, 0.052), (0, 0, 0.0565), 0.0078, STEEL, sides=28)
    model.rod((0, 0, 0.0565), (0, 0, 0.0745), 0.0118, STEEL, sides=28)
    for tooth in range(28):
        angle = 2 * np.pi * tooth / 28
        model.rod((np.cos(angle) * 0.0117, np.sin(angle) * 0.0117, 0.058), (np.cos(angle) * 0.0117, np.sin(angle) * 0.0117, 0.073), 0.0008, STEEL, sides=5)
    model.rod((0, 0, 0.0745), (0, 0, 0.0785), 0.0118, STEEL, sides=28, thin=0.0085)
    model.rod((0, 0, 0.0785), (0, 0, 0.0795), 0.0038, BRIGHT, sides=16)
    return model


def main():
    wanted = sys.argv[1:]
    held = {"m27": m27, "rifle_bolt": rifle_bolt, "sleeve": sleeve}
    for hand in (left, right, works):
        held[f"{hand.__name__}_bare"] = lambda hand=hand: bare(*hand())
        held[f"{hand.__name__}_mitten"] = lambda hand=hand: mitten(*hand())
    for name, build in held.items():
        if wanted and name not in wanted:
            continue
        if name in ("m27", "rifle_bolt"):
            build().write(name, sees=0.05, on_the_ground=False, shade=0.7)
        else:
            build().write(name if name == "sleeve" else f"hand_{name}", sees=0.03, on_the_ground=False, shade=0.55, sharp=1.2)


if __name__ == "__main__":
    main()
