class_name WorksMesh
## What was dug and built along the lines of the map: the trenches and the barbed wire.

static var EARTH := LowPoly.paint(Color(0.27, 0.22, 0.18), 9)
static var DUG := LowPoly.paint(Color(0.17, 0.14, 0.12), 9)
static var SNOW := LowPoly.paint(Color(0.86, 0.89, 0.94), 7)
static var LOG := LowPoly.paint(Color(0.32, 0.23, 0.15), 3)
static var DARK_LOG := LowPoly.paint(Color(0.21, 0.15, 0.1), 3)
static var CHARRED := LowPoly.paint(Color(0.07, 0.06, 0.06), 2)
static var ASH := LowPoly.paint(Color(0.33, 0.32, 0.32), 9)
static var BRICK := LowPoly.paint(Color(0.4, 0.2, 0.15), 6)
const POSTS_APART := 3.0
## A trench from its front to its rear: how far each edge is from the middle, how high it is, and the
## color of the ground up to the next one.
static var TRENCH: Array[Array] = [
	[4.0, -0.05, SNOW], [3.1, 0.42, SNOW], [2.6, 0.54, SNOW], [2.12, 0.5, EARTH],
	[2.0, 0.46, LOG], [1.97, 0.32, DARK_LOG], [1.93, 0.29, LOG], [1.9, 0.16, DARK_LOG], [1.86, 0.13, LOG], [1.82, 0.03, DUG],
	[-1.82, 0.03, LOG], [-1.86, 0.13, DARK_LOG], [-1.9, 0.16, LOG], [-1.93, 0.29, DARK_LOG], [-1.97, 0.32, LOG], [-2.0, 0.46, EARTH],
	[-2.12, 0.5, SNOW], [-2.6, 0.54, SNOW], [-3.1, 0.42, SNOW], [-4.0, -0.05, SNOW],
]
## How far the snow on its edges lies higher or lower than that, in metres.
const HEAPED := 0.07
## A trench follows the ground in steps this long, in metres.
const STEP := 5.0
const STEPS_IN_A_PIECE := 24


## One trench without a break, from corner to corner as the map shows it. It is in pieces, so that those out
## of sight aren't drawn.
static func build_trench(corners: PackedVector2Array) -> Array[ArrayMesh]:
	var pieces: Array[ArrayMesh] = []
	var middles := steps(corners)
	for first in range(0, middles.size() - 1, STEPS_IN_A_PIECE):
		pieces.append(build_piece(middles, first))
	return pieces


## The piece of a trench that begins at this step. `height` says how high the ground is where something is
## drawn.
static func build_piece(middles: PackedVector2Array, first: int, height := WarSession.ground_height) -> ArrayMesh:
	var surface := LowPoly.begin()
	var before := _across(middles, first, height)
	for index in range(first + 1, mini(first + STEPS_IN_A_PIECE, middles.size() - 1) + 1):
		var after := _across(middles, index, height)
		for edge in TRENCH.size() - 1:
			surface.set_color(TRENCH[edge][2])
			# Logs have edges, and snow has none.
			surface.set_smooth_group(0 if TRENCH[edge][2] == SNOW else -1)
			for corner: Vector2i in [Vector2i(0, 0), Vector2i(1, 1), Vector2i(0, 1), Vector2i(0, 0), Vector2i(1, 0), Vector2i(1, 1)]:
				var side := edge + corner.x
				surface.set_uv(Vector2(TRENCH[side][0] + TRENCH[side][1], (index + corner.y) * STEP))
				surface.add_vertex(after[side] if corner.y else before[side])
		before = after
	return LowPoly.finish(surface)


## The corners of a line, with more places between them.
static func steps(corners: PackedVector2Array) -> PackedVector2Array:
	var places: PackedVector2Array = [corners[0]]
	for index in corners.size() - 1:
		var count := ceili(corners[index].distance_to(corners[index + 1]) / STEP)
		for step in count:
			places.append(corners[index].lerp(corners[index + 1], (step + 1.0) / count))
	return places


## The edges of a trench at one place, as they are drawn. At a corner they run between both directions.
static func _across(middles: PackedVector2Array, index: int, height: Callable) -> PackedVector3Array:
	var into := middles[maxi(index - 1, 0)].direction_to(middles[maxi(index, 1)])
	var out := middles[mini(index, middles.size() - 2)].direction_to(middles[mini(index + 1, middles.size() - 1)])
	var along := (into + out).normalized()
	# To the south, where the Soviets come from.
	var ahead := Vector2(along.y, -along.x)
	var edges: PackedVector3Array = []
	for edge in TRENCH:
		var at: Vector2 = middles[index] + ahead * edge[0]
		var place := Vector2(-at.x, at.y)
		var heaped := sin(at.x * 0.9 + at.y * 1.7) * HEAPED if absf(edge[0]) > 2.5 else 0.0
		edges.append(Vector3(place.x, height.call(place) + edge[1] + heaped, place.y))
	return edges


## Rows of posts where a platoon's part of a trench is, left out where there are gaps in the wire.
static func build_posts(part: Transform3D, width: float, gaps: PackedFloat32Array, height := WarSession.ground_height) -> ArrayMesh:
	var surface := LowPoly.begin()
	for at in posts(width, gaps):
		LowPoly.add_box(surface, drawn(part, at, 0.5, height), Vector3(0.12, 1.0, 0.12), LOG)
	return LowPoly.finish(surface)


## Where something in front of a part of a trench is drawn, this far above the ground.
static func drawn(part: Transform3D, at: Vector2, above: float, height := WarSession.ground_height) -> Vector3:
	var place := part * Vector3(at.x, 0.0, at.y)
	return Vector3(place.x, height.call(Vector2(place.x, place.z)) + above, place.z)


static func posts(width: float, gaps: PackedFloat32Array) -> PackedVector2Array:
	var standing: PackedVector2Array = []
	var rows := WarSession.barbed_wire()
	# A little more than its part, so that the wire goes on around the corners of the trench.
	var count := ceili(width / POSTS_APART) + 1
	for z: float in [rows[0].y, rows[1].y]:
		for post in count + 1:
			var x := (post - count / 2.0) * POSTS_APART
			if not _is_flat(x, gaps):
				standing.append(Vector2(x, z))
	return standing


## What a fire leaves of a house: the chimney, the lowest logs and what has fallen in.
static func build_burnt_house() -> ArrayMesh:
	var surface := LowPoly.begin()
	LowPoly.add_box(surface, Vector3(0.0, 0.1, 0.0), Vector3(6.9, 0.35, 4.9), ASH)
	LowPoly.add_box(surface, Vector3(1.4, 2.0, 0.35), Vector3(1.0, 3.8, 1.0), BRICK)
	for side: float in [-1.0, 1.0]:
		LowPoly.add_box(surface, Vector3(0.0, 0.5, side * 2.4), Vector3(7.2, 0.6, 0.3), CHARRED)
		LowPoly.add_box(surface, Vector3(side * 3.4, 0.45, 0.0), Vector3(0.3, 0.5, 5.2), CHARRED)
		LowPoly.add_box(surface, Vector3(side * 3.4, 1.1, -side * 2.4), Vector3(0.3, 1.9, 0.3), CHARRED)
	for beam: Vector3 in [Vector3(-2.2, 0.55, 0.9), Vector3(-0.6, 0.6, -0.8), Vector3(2.6, 0.5, -1.2)]:
		LowPoly.add_box(surface, beam, Vector3(0.3, 0.3, 3.6), CHARRED)
	return LowPoly.finish(surface)


## The two ends of each strand between neighbouring posts, straight along a row or across to the other.
static func strands(width: float, gaps: PackedFloat32Array) -> PackedVector2Array:
	var ends: PackedVector2Array = []
	var standing := posts(width, gaps)
	for from in standing:
		for to in standing:
			if is_equal_approx(to.x - from.x, POSTS_APART):
				ends.append_array([from, to])
	return ends


static func _is_flat(x: float, gaps: PackedFloat32Array) -> bool:
	for gap in gaps:
		if absf(gap - x) <= WarSession.gap_width() / 2.0:
			return true
	return false
