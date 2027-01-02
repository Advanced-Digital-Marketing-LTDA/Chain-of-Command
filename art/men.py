"""Builds the soldiers in every pose they are drawn in, and writes them to game/models/*.men.

A .men file holds one mesh whose corners are given once for each frame, so that the graphics card can pose
thousands of men by itself. All numbers are little-endian: the counts of corners, frames and indices as
32-bit integers, the indices as 32-bit integers, the colors as four bytes for each corner, and then the
positions and the normals of all corners, frame after frame, as four 16-bit floats each.

Metres, with y up. A man faces -z, and his right side is +x.
"""

import sys
from pathlib import Path

import bpy  # noqa: F401  Brings mathutils along.
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

MODELS = Path(__file__).parent.parent / "game" / "models"

# The order of the frames: these, walking, running and digging. crowd.gdshader and crowd.rs count on it.
CYCLE = 8
POSES = ["ready", "aims", "in_trench", "crouches", "prone", "dead_0", "dead_1", "dead_2", "dead_3"]

HIP, KNEE, ANKLE = 0.93, 0.5, 0.09
THIGH, SHIN = HIP - KNEE, KNEE - ANKLE
WAIST, SHOULDER, NECK = 1.02, 1.42, 1.5
UPPER_ARM, FOREARM = 0.29, 0.27

SNOW = (0.80, 0.83, 0.88)
SNOW_SHADE = (0.70, 0.74, 0.80)
WOOL_GRAY = (0.36, 0.38, 0.40)
GREATCOAT = (0.36, 0.30, 0.20)
GREATCOAT_DARK = (0.29, 0.24, 0.16)
HELMET = (0.22, 0.27, 0.17)
FUR = (0.33, 0.30, 0.27)
RED = (0.62, 0.14, 0.11)
SKIN = (0.76, 0.55, 0.44)
LEATHER = (0.20, 0.13, 0.08)
BLACK = (0.09, 0.08, 0.08)
MITTEN = (0.38, 0.35, 0.30)
BIRCH = (0.42, 0.25, 0.12)
STEEL = (0.13, 0.14, 0.16)
CANVAS = (0.44, 0.40, 0.28)


def unit(vector):
    return vector / max(np.linalg.norm(vector), 1e-9)


def turn(axis, angle):
    """The matrix that turns around an axis, counterclockwise when it points at you."""
    x, y, z = unit(np.array(axis, float))
    sin, cos = np.sin(angle), np.cos(angle)
    cross = np.array([[0, -z, y], [z, 0, -x], [-y, x, 0]])
    return np.eye(3) * cos + sin * cross + (1 - cos) * np.outer([x, y, z], [x, y, z])


class Body:
    """A mesh whose corners each follow one or two bones."""

    def __init__(self, sides):
        self.sides = sides
        self.points, self.normals, self.colors, self.weights, self.faces = [], [], [], [], []

    def add(self, points, normals, color, weights, faces):
        first = len(self.points)
        self.points += [np.array(p, float) for p in points]
        self.normals += [np.array(n, float) for n in normals]
        colors = color if isinstance(color, list) else [color] * len(points)
        self.colors += colors
        self.weights += weights if isinstance(weights, list) else [weights] * len(points)
        self.faces += [tuple(first + index for index in face) for face in faces]

    def loft(self, rings, color, sides=None, closed=(True, True)):
        """Rings around the y axis from the top down: middle, half width, half depth, bones and color."""
        sides = sides or self.sides
        points, colors, weights, faces = [], [], [], []
        for middle, wide, deep, bones, *own in rings:
            for side in range(sides):
                angle = 2 * np.pi * (side + 0.5) / sides
                points.append(np.array(middle) + [np.sin(angle) * wide, 0, np.cos(angle) * deep])
                colors.append(own[0] if own else color)
                weights.append(bones(np.sin(angle)) if callable(bones) else bones)
        for ring in range(len(rings) - 1):
            for side in range(sides):
                here, right = ring * sides + side, ring * sides + (side + 1) % sides
                faces += [(here, here + sides, right), (right, here + sides, right + sides)]
        for end, is_closed in zip((0, len(rings) - 1), closed):
            if is_closed:
                points.append(np.array(rings[end][0], float))
                colors.append(colors[end * sides])
                weights.append(weights[end * sides])
                middle = len(points) - 1
                for side in range(sides):
                    a, b = end * sides + side, end * sides + (side + 1) % sides
                    faces.append((middle, a, b) if end == 0 else (middle, b, a))
        self.add(points, smooth(points, faces), colors, weights, faces)

    def box(self, middle, size, color, bones, tilt=None):
        """With hard edges."""
        tilt = np.eye(3) if tilt is None else tilt
        for axis in range(3):
            for direction in (-1, 1):
                out, across, along = np.zeros(3), np.zeros(3), np.zeros(3)
                out[axis], across[(axis + 1) % 3], along[(axis + 2) % 3] = direction, direction, 1
                corners = [out + across * x + along * y for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
                points = [np.array(middle) + tilt @ (corner * np.array(size) / 2) for corner in corners]
                self.add(points, [tilt @ out] * 4, color, bones, [(0, 1, 2), (0, 2, 3)])


def smooth(points, faces):
    points = np.array(points)
    normals = np.zeros_like(points)
    for a, b, c in faces:
        flat = np.cross(points[b] - points[a], points[c] - points[a])
        for corner in (a, b, c):
            normals[corner] += flat
    return [unit(normal) for normal in normals]


def one(bone):
    return {bone: 1.0}


def both(first, second, part=0.5):
    return {first: part, second: 1.0 - part}


def build(kind, detailed):
    """The man as he stands with his arms hanging down. His rifle lies at the origin and is posed by itself."""
    body = Body(9 if detailed else 5)
    is_finn = kind != "soviet"
    clothes = SNOW if is_finn else GREATCOAT
    shade = SNOW_SHADE if is_finn else GREATCOAT_DARK
    legs = SNOW_SHADE if is_finn else GREATCOAT_DARK
    boots = LEATHER if is_finn else BLACK

    for name, side in (("l", -1), ("r", 1)):
        thigh, shin, foot = "thigh_" + name, "shin_" + name, "foot_" + name
        x = 0.1 * side
        rings = [
            ((x, HIP + 0.02, 0), 0.105, 0.12, one(thigh)),
            ((x, 0.72, 0), 0.095, 0.105, one(thigh)),
            ((x, KNEE + 0.05, 0), 0.08, 0.088, both(thigh, shin, 0.75)),
            ((x, KNEE - 0.05, 0), 0.077, 0.085, both(thigh, shin, 0.25)),
            ((x, 0.36, 0.005), 0.075, 0.082, one(shin)),
        ]
        if not detailed:
            rings = [rings[0], ((x, KNEE, 0), 0.08, 0.088, both(thigh, shin)), rings[4]]
        body.loft(rings, legs, closed=(False, False))
        # The leg of the boot, and the foot in front of it.
        body.loft(
            [
                ((x, 0.37, 0.005), 0.072, 0.08, one(shin)),
                ((x, 0.12, 0.01), 0.056, 0.066, one(shin)),
                ((x, 0.0, 0.01), 0.058, 0.07, one(foot)),
            ],
            boots,
        )
        body.box((x, 0.045, -0.075), (0.1, 0.09, 0.19), boots, one(foot))

        arm, forearm = "arm_" + name, "forearm_" + name
        x = 0.205 * side
        elbow, wrist = SHOULDER - UPPER_ARM, SHOULDER - UPPER_ARM - FOREARM
        rings = [
            ((x - 0.03 * side, SHOULDER + 0.055, 0), 0.05, 0.06, both(arm, "chest")),
            ((x, SHOULDER, 0), 0.075, 0.08, both(arm, "chest", 0.8)),
            ((x, SHOULDER - 0.14, 0), 0.068, 0.072, one(arm)),
            ((x, elbow + 0.04, 0), 0.06, 0.065, both(arm, forearm, 0.75)),
            ((x, elbow - 0.04, 0), 0.058, 0.063, both(arm, forearm, 0.25)),
            ((x, wrist + 0.06, 0), 0.054, 0.057, one(forearm)),
        ]
        if not detailed:
            rings = [rings[1], ((x, elbow, 0), 0.06, 0.064, both(arm, forearm)), rings[5]]
        body.loft(rings, clothes)
        body.loft(
            [
                ((x, wrist + 0.07, 0), 0.042, 0.046, one(forearm)),
                ((x, wrist - 0.02, 0), 0.043, 0.05, one(forearm)),
                ((x, wrist - 0.09, 0), 0.03, 0.036, one(forearm)),
            ],
            MITTEN if is_finn else BLACK,
            sides=6 if detailed else 4,
        )

    # The coat with its skirt, which follows the legs.
    hem = 0.66 if is_finn else 0.4

    def with_the_legs(part):
        def weights(right):
            to_the_right = np.clip(0.5 + right * 0.9, 0, 1)
            return {"pelvis": 1 - part, "thigh_r": part * to_the_right, "thigh_l": part * (1 - to_the_right)}

        return weights

    flares = 0.0 if is_finn else 0.035
    rings = [
        ((0, NECK + 0.02, 0.0), 0.07, 0.075, one("chest")),
        ((0, SHOULDER + 0.05, 0.005), 0.15, 0.1, one("chest")),
        ((0, SHOULDER - 0.04, 0.005), 0.2, 0.125, one("chest")),
        ((0, 1.22, 0), 0.19, 0.135, one("chest")),
        ((0, WAIST + 0.05, 0), 0.165, 0.125, both("chest", "pelvis", 0.7)),
        ((0, WAIST - 0.01, 0), 0.165, 0.125, both("chest", "pelvis", 0.2)),
        ((0, HIP - 0.04, 0), 0.195 + flares, 0.15 + flares, with_the_legs(0.35)),
        ((0, (HIP + hem) / 2 - 0.04, 0), 0.21 + flares, 0.165 + flares, with_the_legs(0.8), clothes),
        ((0, hem, 0), 0.215 + 1.4 * flares, 0.17 + 1.4 * flares, with_the_legs(0.95), shade),
    ]
    if not detailed:
        rings = [rings[index] for index in (0, 2, 5, 6, 8)]
    body.loft(rings, clothes, closed=(True, False))
    if detailed:
        # The inside of the skirt, so that nobody looks through it.
        up = [((0, hem, 0), 0.2 + flares, 0.155 + flares, with_the_legs(0.85)), ((0, hem + 0.2, 0), 0.05, 0.05, with_the_legs(0.4))]
        body.loft(up[::-1], shade, closed=(True, False))

    belt = BLACK if is_finn else LEATHER
    body.loft(
        [((0, WAIST + 0.045, 0), 0.172, 0.132, both("chest", "pelvis", 0.6)), ((0, WAIST - 0.005, 0), 0.172, 0.132, both("chest", "pelvis", 0.3))],
        belt,
        closed=(False, False),
    )
    if detailed:
        for side in (-1, 1):
            body.box((0.085 * side, WAIST + 0.015, -0.14), (0.075, 0.085, 0.045), LEATHER, one("pelvis"))
        body.box((0, WAIST + 0.02, -0.134), (0.045, 0.05, 0.012), STEEL, one("pelvis"))

    # Neck, face and nose.
    if detailed:
        body.loft([((0, 1.56, 0), 0.052, 0.056, one("head")), ((0, 1.47, 0), 0.056, 0.06, one("chest"))], SKIN)
    body.loft(
        [
            ((0, 1.745, 0.005), 0.05, 0.06, one("head")),
            ((0, 1.7, 0), 0.076, 0.092, one("head")),
            ((0, 1.62, -0.002), 0.078, 0.095, one("head")),
            ((0, 1.56, -0.012), 0.062, 0.078, one("head")),
            ((0, 1.525, -0.022), 0.036, 0.048, one("head")),
        ][:: 1 if detailed else 2],
        SKIN,
    )
    if detailed:
        body.box((0, 1.608, -0.1), (0.022, 0.04, 0.03), SKIN, one("head"), turn((1, 0, 0), 0.25))
        for side in (-1, 1):
            body.box((0.032 * side, 1.632, -0.0905), (0.015, 0.007, 0.01), LEATHER, one("head"))

    if kind == "soviet":
        add_a_helmet(body, detailed)
        # A rolled tent over his shoulder and the bag of his gas mask.
        if detailed:
            add_a_roll(body)
        body.box((-0.2, WAIST - 0.09, 0.06), (0.09, 0.2, 0.2), CANVAS, one("pelvis"))
    elif kind == "leader":
        add_a_fur_cap(body, RED, detailed)
        body.box((0.0, 1.2, -0.155), (0.15, 0.09, 0.06), BLACK, one("chest"))
        body.box((0.19, WAIST - 0.06, 0.0), (0.06, 0.19, 0.12), LEATHER, one("pelvis"))
    else:
        add_a_hood(body, detailed)
        body.box((0.13, WAIST - 0.03, 0.14), (0.13, 0.16, 0.07), CANVAS, one("pelvis"))
    if kind == "runner":
        body.box((-0.21, WAIST - 0.13, 0.03), (0.07, 0.24, 0.3), LEATHER, one("pelvis"))
        lies = turn((0, 0, 1), 0.62)
        for z in (-0.148, 0.148):
            body.box((-0.02, 1.23, z), (0.045, 0.52, 0.012), LEATHER, one("chest"), lies)

    add_a_rifle(body, detailed, is_finn)
    add_a_spade(body)
    return body


def add_a_hood(body, detailed):
    rings = [
        ((0, 1.785, 0.02), 0.035, 0.045, one("head")),
        ((0, 1.755, 0.015), 0.085, 0.1, one("head")),
        ((0, 1.68, 0.02), 0.108, 0.122, one("head")),
        ((0, 1.6, 0.035), 0.105, 0.112, one("head")),
        ((0, 1.52, 0.03), 0.105, 0.1, both("head", "chest")),
        ((0, 1.45, 0.01), 0.14, 0.11, one("chest")),
    ]
    first = len(body.points)
    body.loft(rings if detailed else [rings[0], rings[2], rings[5]], SNOW, sides=12 if detailed else 6, closed=(True, False))
    # It is open in front of the face.
    for index in range(first, len(body.points)):
        point = body.points[index]
        if 1.5 < point[1] < 1.72 and point[2] < -0.03:
            point[2] = -0.045
            point[0] = np.copysign(max(abs(point[0]), 0.088), point[0] or 1)


def add_a_fur_cap(body, color, detailed):
    body.loft(
        [
            ((0, 1.8, 0.005), 0.07, 0.085, one("head")),
            ((0, 1.775, 0.005), 0.098, 0.115, one("head")),
            ((0, 1.69, 0.005), 0.1, 0.118, one("head")),
        ],
        color,
        sides=10 if detailed else 5,
    )
    body.box((0, 1.725, -0.112), (0.13, 0.07, 0.025), FUR, one("head"))
    for side in (-1, 1):
        body.box((0.1 * side, 1.65, 0.02), (0.022, 0.12, 0.1), FUR, one("head"))


def add_a_helmet(body, detailed):
    """The SSh-36, with its wide brim and the crest on top."""
    body.loft(
        [
            ((0, 1.822, 0.01), 0.04, 0.05, one("head")),
            ((0, 1.795, 0.01), 0.092, 0.108, one("head")),
            ((0, 1.74, 0.01), 0.116, 0.134, one("head")),
            ((0, 1.7, 0.01), 0.12, 0.14, one("head")),
            ((0, 1.668, 0.012), 0.148, 0.166, one("head")),
        ][:: 1 if detailed else 2],
        HELMET,
        sides=12 if detailed else 6,
    )
    if detailed:
        body.box((0, 1.825, 0.01), (0.02, 0.022, 0.13), HELMET, one("head"))
        for side in (-1, 1):
            body.box((0.08 * side, 1.6, -0.02), (0.008, 0.15, 0.018), LEATHER, one("head"))


def add_a_roll(body):
    """From his left shoulder to his right hip, around him."""
    count, sides = 14, 5
    points, faces = [], []
    lies = turn((0, 0, 1), -0.72)
    for step in range(count):
        angle = 2 * np.pi * step / count
        out = np.array([np.cos(angle), 0, np.sin(angle)])
        for side in range(sides):
            around = 2 * np.pi * side / sides
            ring = out * np.array([0.235, 0, 0.165]) + (out * np.cos(around) + np.array([0, np.sin(around), 0])) * 0.042
            points.append(lies @ ring + [0.0, 1.22, 0.0])
    for step in range(count):
        for side in range(sides):
            a, b = step * sides + side, step * sides + (side + 1) % sides
            c, d = ((step + 1) % count) * sides + side, ((step + 1) % count) * sides + (side + 1) % sides
            faces += [(a, b, c), (b, d, c)]
    body.add(points, smooth(points, faces), CANVAS, one("chest"), faces)


def add_a_rifle(body, detailed, is_finn):
    """It points along -z, and the origin is its grip."""
    rifle = one("rifle")
    muzzle = -0.72 if is_finn else -0.78
    if not detailed:
        body.box((0, -0.01, -0.02), (0.045, 0.07, 0.75), BIRCH, rifle)
        body.box((0, 0.02, (muzzle - 0.35) / 2), (0.025, 0.025, 0.4), STEEL, rifle)
        return
    body.box((0, -0.05, 0.27), (0.036, 0.115, 0.2), BIRCH, rifle, turn((1, 0, 0), 0.12))
    body.box((0, -0.018, 0.1), (0.036, 0.055, 0.2), BIRCH, rifle, turn((1, 0, 0), 0.2))
    body.box((0, 0.0, -0.2), (0.042, 0.045, 0.52), BIRCH, rifle)
    body.box((0, 0.024, -0.02), (0.03, 0.022, 0.22), STEEL, rifle)
    body.box((0, -0.045, -0.06), (0.02, 0.055, 0.07), STEEL, rifle)
    body.box((0.035, 0.02, 0.05), (0.05, 0.012, 0.012), STEEL, rifle)
    body.box((0, 0.018, (muzzle - 0.4) / 2), (0.02, 0.02, abs(muzzle) - 0.4), STEEL, rifle)
    body.box((0, 0.036, muzzle + 0.06), (0.024 if is_finn else 0.008, 0.024, 0.014), STEEL, rifle)
    if not is_finn:
        # Soviet riflemen kept their bayonets on.
        body.box((0.014, 0.018, muzzle - 0.2), (0.009, 0.009, 0.42), (0.4, 0.42, 0.45), rifle)


def add_a_spade(body):
    """It stands on the tip of its blade, which is the origin."""
    spade = one("spade")
    body.box((0, 0.13, 0), (0.17, 0.26, 0.014), STEEL, spade)
    body.box((0, 0.58, 0), (0.034, 0.68, 0.034), BIRCH, spade)
    body.box((0, 0.93, 0), (0.13, 0.034, 0.034), BIRCH, spade)


def darken_the_corners(body):
    """Bakes how much sky each corner sees into its color."""
    points = [Vector(point) for point in body.points]
    # The rifle moves about, and the coat doesn't always hide the thighs under it.
    moves_about = [set(weights) <= {"rifle", "spade", "thigh_l", "thigh_r"} for weights in body.weights]
    faces = [face for face in body.faces if not moves_about[face[0]]]
    tree = BVHTree.FromPolygons(points, faces)
    rays = sphere(64)
    colors = []
    for point, normal, color, is_apart in zip(body.points, body.normals, body.colors, moves_about):
        sees = 1.0
        if not is_apart:
            free = [ray for ray in rays if ray @ normal > 0.1]
            start = Vector(point + normal * 0.008)
            blocked = sum(tree.ray_cast(start, Vector(ray), 0.45)[0] is not None for ray in free)
            sees = 1.0 - 0.75 * blocked / len(free)
        colors.append([*(np.array(color) * sees), 1.0])
    return np.array(colors)


def sphere(count):
    index = np.arange(count) + 0.5
    height, angle = 1 - 2 * index / count, np.pi * (1 + 5**0.5) * index
    flat = np.sqrt(1 - height**2)
    return np.stack([flat * np.cos(angle), height, flat * np.sin(angle)], axis=1)


class Pose:
    """Where each bone is: a matrix, and the place of its upper end."""

    def __init__(self, pelvis, tilt, chest, head, feet, knees, rifle, elbows=((-0.5, -0.8, 0.1), (0.7, -0.7, 0.25))):
        """`tilt` turns the pelvis, and `chest` and `head` turn on from there. `feet` are a place and how far
        the toes point down. `rifle` is the place of its grip and its matrix, or nothing if he has dropped it."""
        self.bones = {}
        pelvis = np.array(pelvis, float)
        self.rests = {
            "pelvis": np.array([0, HIP, 0.0]), "chest": np.array([0, WAIST, 0.0]), "head": np.array([0, NECK, 0.0]),
            "rifle": np.zeros(3), "spade": np.zeros(3),
        }
        # Nobody shows his spade until he digs.
        self.bones["spade"] = (np.zeros((3, 3)), np.array(pelvis, float))
        self.bones["pelvis"] = (tilt, pelvis)
        upright = tilt @ chest
        waist = pelvis + tilt @ (self.rests["chest"] - self.rests["pelvis"])
        self.bones["chest"] = (upright, waist)
        neck = waist + upright @ (self.rests["head"] - self.rests["chest"])
        self.bones["head"] = (upright @ head, neck)
        for name, side, foot, knee in (("l", -1, feet[0], knees[0]), ("r", 1, feet[1], knees[1])):
            hip = pelvis + tilt @ np.array([0.1 * side, 0, 0])
            ankle, dips = np.array(foot[0], float), foot[1]
            facing = foot[2] if len(foot) > 2 else np.eye(3)
            self.limb(("thigh_" + name, "shin_" + name), (THIGH, SHIN), hip, ankle, np.array(knee, float), tilt @ [0, 0, -1.0])
            end = self.end_of("shin_" + name, SHIN)
            self.bones["foot_" + name] = (facing @ turn((1, 0, 0), -dips), end)
            for bone, y in (("thigh_", HIP), ("shin_", KNEE), ("foot_", ANKLE)):
                self.rests[bone + name] = np.array([0.1 * side, y, 0])
        grip, points = rifle
        self.bones["rifle"] = (points, np.array(grip, float))
        for name, side, elbow in (("l", -1, elbows[0]), ("r", 1, elbows[1])):
            shoulder = waist + upright @ (np.array([0.205 * side, SHOULDER, 0]) - self.rests["chest"])
            held = np.array([0, -0.035, -0.27]) if side < 0 else np.array([0, -0.045, 0.06])
            hand = np.array(grip) + points @ held
            self.limb(("arm_" + name, "forearm_" + name), (UPPER_ARM, FOREARM + 0.045), shoulder, hand, upright @ np.array(elbow, float), upright @ [0, 0, -1.0])
            for bone, y in (("arm_", SHOULDER), ("forearm_", SHOULDER - UPPER_ARM)):
                self.rests[bone + name] = np.array([0.205 * side, y, 0])

    def digs_with(self, tip, along):
        """Both hands on a spade with its tip there and its handle that way, and his rifle on his back."""
        tip, up = np.array(tip, float), unit(np.array(along, float))
        across = unit(np.cross(up, [0, 0, 1.0]) if abs(up[2]) < 0.9 else np.array([1.0, 0, 0]))
        points = np.stack([across, up, np.cross(across, up)], axis=1)
        self.bones["spade"] = (points, tip)
        upright, waist = self.bones["chest"]
        slung = upright @ turn((0, 0, 1), 0.5) @ turn((1, 0, 0), np.pi / 2)
        self.bones["rifle"] = (slung, waist + upright @ np.array([0.08, 0.1, 0.17]))
        self.reach(-1, tip + up * 0.45, (-1, -0.4, 0.2))
        return self.reach(1, tip + up * 0.9, (1, -0.2, 0.5))

    def reach(self, side, hand, elbow):
        """Moves one hand somewhere else."""
        name = "l" if side < 0 else "r"
        upright, _ = self.bones["chest"]
        _, shoulder = self.bones["arm_" + name]
        self.limb(("arm_" + name, "forearm_" + name), (UPPER_ARM, FOREARM + 0.045), shoulder, np.array(hand, float), np.array(elbow, float), upright @ [0, 0, -1.0])
        return self

    def end_of(self, bone, length):
        matrix, start = self.bones[bone]
        return start + matrix @ np.array([0, -length, 0])

    def limb(self, bones, lengths, start, end, bends_to, ahead):
        """Bends a limb of two bones so that it ends there, with its joint towards `bends_to`."""
        first, second = lengths
        way = end - start
        distance = np.clip(np.linalg.norm(way), abs(first - second) + 0.02, first + second - 0.004)
        way = unit(way)
        aside = unit(bends_to - way * (bends_to @ way))
        along = (first**2 - second**2 + distance**2) / (2 * distance)
        joint = start + way * along + aside * np.sqrt(max(first**2 - along**2, 0))
        end = start + way * distance
        for bone, one_end, other in ((bones[0], start, joint), (bones[1], joint, end)):
            down = unit(other - one_end)
            # The front of the bone stays as close to the front of the body as it can.
            back = -unit(ahead - down * (ahead @ down))
            up = -down
            self.bones[bone] = (np.stack([np.cross(up, back), up, back], axis=1), one_end)

    def place(self, points, normals, weights):
        placed, turned = np.zeros_like(points), np.zeros_like(normals)
        for bone, (matrix, at) in self.bones.items():
            part = weights[:, BONES.index(bone)][:, None]
            placed += part * ((points - self.rests[bone]) @ matrix.T + at)
            turned += part * (normals @ matrix.T)
        return placed, turned / np.maximum(np.linalg.norm(turned, axis=1), 1e-9)[:, None]


BONES = ["pelvis", "chest", "head", "rifle", "spade"] + [part + side for part in ("thigh_", "shin_", "foot_", "arm_", "forearm_") for side in "lr"]

LEVEL = np.eye(3)
FORWARD = (0, 0, -1)


def leans(angle):
    """Forwards, towards -z."""
    return turn((1, 0, 0), -angle)


def turns(angle):
    """To the left."""
    return turn((0, 1, 0), angle)


def poses():
    all_poses = {}
    across = turns(0.95) @ turn((1, 0, 0), 0.45)
    all_poses["ready"] = Pose(
        (0, 0.925, 0), turns(-0.12), leans(0.05), LEVEL,
        [((-0.13, ANKLE, -0.08), 0), ((0.14, ANKLE, 0.08), 0, turns(-0.35))], [FORWARD, (0.2, 0, -1)],
        ((0.09, 1.08, -0.24), across),
    )
    # Behind his sights, half turned to the right, with his cheek on the butt.
    all_poses["aims"] = Pose(
        (0, 0.89, 0.03), turns(-0.55), leans(0.16) @ turns(-0.1), turns(0.55) @ turn((0, 0, 1), -0.16) @ leans(0.12),
        [((-0.15, ANKLE, -0.2), 0), ((0.16, ANKLE, 0.22), 0, turns(-0.7))], [FORWARD, (0.4, 0, -1)],
        ((0.115, 1.47, -0.3), LEVEL),
    )
    # The floor of a trench is only as deep as its parapet is high, so he stands with bent legs.
    all_poses["in_trench"] = Pose(
        (0, 0.5, 0.16), turns(-0.5), leans(0.42), turns(0.5) @ leans(-0.22) @ turn((0, 0, 1), -0.1),
        [((-0.16, ANKLE, -0.2), 0), ((0.18, ANKLE + 0.03, 0.36), 0.9)], [(-0.3, 0.6, -1), (0.35, 0.1, -1)],
        ((0.1, 0.99, -0.34), LEVEL),
    )
    all_poses["crouches"] = Pose(
        (0, 0.3, 0.14), LEVEL, leans(0.62), leans(-0.3),
        [((-0.16, ANKLE, -0.16), 0), ((0.17, ANKLE + 0.02, 0.1), 0.7)], [(-0.45, 0.8, -1), (0.5, 0.5, -1)],
        ((0.12, 0.52, -0.33), turns(0.75) @ turn((1, 0, 0), 0.75)),
    )
    down = leans(np.pi / 2 - 0.07)
    all_poses["prone"] = Pose(
        (0, 0.17, 0.55), down, leans(-0.33), leans(-0.95) @ turn((0, 0, 1), -0.1),
        [((-0.27, 0.09, 1.36), 1.4), ((0.26, 0.09, 1.34), 1.4)], [(-0.7, -0.1, -0.2), (0.7, -0.1, -0.2)],
        ((0.1, 0.36, -0.36), LEVEL), ((-0.6, -0.5, -0.6), (0.8, -0.5, -0.6)),
    )
    all_poses |= the_dead(down)
    for step in range(CYCLE):
        all_poses[f"walk_{step}"] = strides(step / CYCLE, 0.33, 0.13, 0.9, 0.09, across)
    for step in range(CYCLE):
        all_poses[f"run_{step}"] = strides(step / CYCLE, 0.46, 0.34, 0.86, 0.3, across)
    for step in range(CYCLE):
        all_poses[f"dig_{step}"] = digs(step)
    return all_poses


def the_dead(down):
    """On the back, on the front, on the side and with a knee up. Their rifles lie beside them."""
    lies_flat = turn((0, 0, 1), np.pi / 2)
    on_the_back = turn((1, 0, 0), np.pi / 2)
    side = turns(0.5) @ turn((0, 0, 1), np.pi / 2 - 0.15) @ leans(0.2)
    return {
        "dead_0": Pose(
            (0, 0.13, 0), on_the_back, turn((0, 0, 1), 0.12), turn((0, 1, 0), 0.6),
            [((-0.3, 0.1, -0.8), -1.2), ((0.22, 0.1, -0.82), -1.2)], [(-0.5, 1, 0), (0.5, 1, 0)],
            ((0.62, 0.03, 0.1), turns(0.35) @ lies_flat),
        ).reach(-1, (-0.62, 0.05, 0.62), (-1, 0.1, 0)).reach(1, (0.5, 0.05, 0.25), (1, 0.1, 0.3)),
        "dead_1": Pose(
            (0, 0.14, 0), down, turn((0, 0, 1), -0.15), turn((0, 1, 0), 0.8),
            [((-0.3, 0.08, 0.78), 1.4), ((0.2, 0.08, 0.83), 1.4)], [(-1, 0, 0), (1, 0, 0)],
            ((0.5, 0.03, -0.75), turns(-0.5) @ lies_flat),
        ).reach(-1, (-0.3, 0.05, -0.98), (-1, 0, 0)).reach(1, (0.5, 0.05, -0.32), (1, 0, -0.4)),
        "dead_2": Pose(
            (0, 0.18, 0), side, leans(0.35), leans(0.25),
            [((0.5, 0.08, -0.25), 0.3), ((0.72, 0.12, 0.1), 0.3)], [(0.2, 0, -1), (0.3, 0.2, -1)],
            ((-0.35, 0.03, -0.6), turns(1.2) @ lies_flat),
        ).reach(-1, (-0.35, 0.06, -0.5), (0, 0, -1)).reach(1, (-0.3, 0.1, -0.35), (0, 1, -0.5)),
        "dead_3": Pose(
            (0, 0.13, 0), on_the_back, turn((0, 0, 1), -0.2), turn((0, 1, 0), -0.7),
            [((-0.14, 0.1, -0.45), 0.0), ((0.36, 0.1, -0.76), -1.2)], [(-0.4, 1, 0), (0.6, 0.7, 0)],
            ((-0.6, 0.03, -0.2), turns(-0.2) @ lies_flat),
        ).reach(-1, (-0.16, 0.27, 0.22), (-1, 0.3, 0)).reach(1, (0.72, 0.05, 0.5), (1, 0.1, 0)),
    }


def digs(step):
    """One moment of digging: he drives the spade in, bends it loose, lifts the earth and throws it aside."""
    tip, along, lean, aside = [
        ((0.0, 0.16, -0.5), (0.12, 0.9, 0.3), 0.42, 0.0),
        ((0.0, -0.1, -0.46), (0.1, 0.9, 0.3), 0.62, 0.0),
        ((0.0, -0.13, -0.46), (0.08, 0.72, 0.6), 0.72, 0.0),
        ((0.0, 0.05, -0.56), (0.05, 0.5, 0.8), 0.68, 0.0),
        ((0.2, 0.45, -0.62), (-0.1, 0.45, 0.8), 0.46, -0.25),
        ((0.62, 0.85, -0.5), (-0.55, 0.3, 0.6), 0.24, -0.6),
        ((0.85, 1.05, -0.3), (-0.8, 0.15, 0.4), 0.16, -0.85),
        ((0.4, 0.55, -0.5), (-0.3, 0.65, 0.5), 0.26, -0.35),
    ][step]
    return Pose(
        (0, 0.82 - 0.12 * lean, 0.12 + 0.1 * lean), turns(aside * 0.3), leans(lean) @ turns(aside * 0.6), leans(-0.1),
        [((-0.17, ANKLE, -0.22), 0), ((0.18, ANKLE, 0.2), 0.2, turns(-0.4))], [(-0.2, 0.1, -1), (0.3, 0, -1)],
        ((0, 0, 0), LEVEL),
    ).digs_with(tip, along)


def strides(part, reach, lift, height, lean, rifle):
    """One moment of walking or running. Each foot goes back on the ground and forward through the air."""

    def foot(phase, side):
        angle = 2 * np.pi * phase
        ahead = np.cos(angle) * reach
        raised = max(0.0, -np.sin(angle))
        dips = 0.9 * raised * (reach / 0.46) + (0.5 if ahead > 0.6 * reach else 0) * -0.4
        return (0.085 * side, ANKLE + lift * raised**0.8, 0.04 - ahead), dips

    swing = 2 * np.pi * part
    bounce = 0.03 * abs(np.sin(swing + 0.4)) * (reach / 0.4)
    sways = 0.12 * np.cos(swing)
    grip = np.array([0.09, height + 0.13 + bounce, -0.27 - lean * 0.45]) + [0.02 * np.cos(swing), 0, 0]
    return Pose(
        (0, height + bounce, 0), turns(sways), leans(lean) @ turns(-2 * sways), leans(-lean * 0.8),
        [foot(part, -1), foot(part + 0.5, 1)], [FORWARD, FORWARD], (grip, turns(sways) @ rifle),
    )


def write(name, body):
    points, normals = np.array(body.points), np.array(body.normals)
    colors = darken_the_corners(body)
    weights = np.array([[each.get(bone, 0.0) for bone in BONES] for each in body.weights])
    frames = [pose.place(points, normals, weights) for pose in poses().values()]
    indices = np.array(body.faces)[:, ::-1].flatten()  # Godot draws the clockwise side.
    head = np.array([len(points), len(frames), len(indices)], "<i4")
    four = lambda values: np.concatenate([values, np.zeros((len(values), 1))], axis=1).astype("<f2").tobytes()
    data = head.tobytes() + indices.astype("<i4").tobytes()
    data += (np.clip(colors, 0, 1) * 255).round().astype("u1").tobytes()
    data += b"".join(four(placed) for placed, _ in frames) + b"".join(four(turned) for _, turned in frames)
    MODELS.mkdir(exist_ok=True)
    (MODELS / f"{name}.men").write_bytes(data)
    print(f"{name}: {len(points)} corners, {len(indices) // 3} triangles, {len(frames)} frames, {len(data)} bytes")


if __name__ == "__main__":
    for kind in ("finn", "leader", "runner", "soviet"):
        for detailed in (True, False):
            write(kind if detailed else kind + "_far", build(kind, detailed))
    sys.exit()
