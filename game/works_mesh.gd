class_name WorksMesh
## What was dug and built: the trenches, the barbed wire, the bunkers and the houses of the villages.

const EARTH := Color(0.3, 0.25, 0.21)
const DUG := Color(0.2, 0.16, 0.13)
const SNOW := Color(0.86, 0.9, 0.96)
const LOG := Color(0.33, 0.23, 0.15)
const DARK := Color(0.07, 0.06, 0.06)
const STEEL := Color(0.3, 0.34, 0.3)
const POSTS_APART := 3.0
## A trench from its front to its rear: how far each edge is from the middle, how high it is, and the
## color of the ground up to the next one.
const TRENCH: Array[Array] = [
	[3.6, 0.0, SNOW], [2.9, 0.5, SNOW], [2.1, 0.5, EARTH], [1.8, 0.05, DUG],
	[-1.8, 0.05, EARTH], [-2.1, 0.5, SNOW], [-2.9, 0.5, SNOW], [-3.6, 0.0, SNOW],
]
## A trench follows the ground in steps this long, in metres.
const STEP := 10.0


## One trench without a break, from corner to corner as the map shows it.
static func build_trench(corners: PackedVector2Array) -> ArrayMesh:
	var surface := LowPoly.begin()
	var middles := _steps(corners)
	var before := _across(middles, 0)
	for index in range(1, middles.size()):
		var after := _across(middles, index)
		for edge in TRENCH.size() - 1:
			surface.set_color(TRENCH[edge][2])
			for corner: Vector3 in [before[edge], after[edge + 1], after[edge], before[edge], before[edge + 1], after[edge + 1]]:
				surface.add_vertex(corner)
		before = after
	return LowPoly.finish(surface)


## The corners of a line, with more places between them.
static func _steps(corners: PackedVector2Array) -> PackedVector2Array:
	var places: PackedVector2Array = [corners[0]]
	for index in corners.size() - 1:
		var count := ceili(corners[index].distance_to(corners[index + 1]) / STEP)
		for step in count:
			places.append(corners[index].lerp(corners[index + 1], (step + 1.0) / count))
	return places


## The edges of a trench at one place, as they are drawn. At a corner they run between both directions.
static func _across(middles: PackedVector2Array, index: int) -> PackedVector3Array:
	var into := middles[maxi(index - 1, 0)].direction_to(middles[maxi(index, 1)])
	var out := middles[mini(index, middles.size() - 2)].direction_to(middles[mini(index + 1, middles.size() - 1)])
	var along := (into + out).normalized()
	# To the south, where the Soviets come from.
	var ahead := Vector2(along.y, -along.x)
	var edges: PackedVector3Array = []
	for edge in TRENCH:
		var at: Vector2 = middles[index] + ahead * edge[0]
		var drawn := Vector2(-at.x, at.y)
		edges.append(Vector3(drawn.x, WarSession.ground_height(drawn) + edge[1], drawn.y))
	return edges


## Low, long and covered in snow, with a dark slit to shoot from. It faces -z.
static func build_bunker() -> ArrayMesh:
	var surface := LowPoly.begin()
	LowPoly.add_box(surface, Vector3(0.0, 0.7, 0.0), Vector3(4.6, 1.4, 3.6), LOG)
	LowPoly.add_box(surface, Vector3(0.0, 1.55, 0.0), Vector3(5.2, 0.4, 4.2), SNOW)
	LowPoly.add_box(surface, Vector3(0.0, 0.95, -1.8), Vector3(2.6, 0.35, 0.1), DARK)
	return LowPoly.finish(surface)


## A Bofors gun with its shield, wheels and split trail, 2.5 metres long.
static func build_tank_gun() -> ArrayMesh:
	var surface := LowPoly.begin()
	LowPoly.add_box(surface, Vector3(0.0, 1.0, -0.7), Vector3(0.09, 0.09, 1.7), STEEL)
	LowPoly.add_box(surface, Vector3(0.0, 1.0, 0.2), Vector3(0.2, 0.22, 0.5), DARK)
	for side: float in [-1.0, 1.0]:
		LowPoly.add_box(surface, Vector3(0.35 * side, 0.95, -0.15), Vector3(0.5, 0.75, 0.05), STEEL)
		LowPoly.add_box(surface, Vector3(0.62 * side, 0.6, 0.0), Vector3(0.1, 0.65, 0.65), DARK)
		LowPoly.add_box(surface, Vector3(0.3 * side, 0.55, 0.95), Vector3(0.09, 0.09, 1.7), STEEL)
	return LowPoly.finish(surface)


static func build_ruin() -> ArrayMesh:
	var surface := LowPoly.begin()
	LowPoly.add_box(surface, Vector3(0.0, 0.2, 0.0), Vector3(4.6, 0.4, 3.6), DARK)
	for side: float in [-1.0, 1.0]:
		LowPoly.add_box(surface, Vector3(2.0 * side, 0.5, 0.4 * side), Vector3(0.5, 1.0, 3.0), LOG)
		LowPoly.add_box(surface, Vector3(0.7 * side, 0.5, 0.9 * side), Vector3(0.35, 0.35, 3.4), LOG)
	return LowPoly.finish(surface)


static func build_house() -> ArrayMesh:
	var surface := LowPoly.begin()
	LowPoly.add_box(surface, Vector3(0.0, 1.5, 0.0), Vector3(7.0, 3.0, 5.0), LOG)
	LowPoly.add_box(surface, Vector3(0.0, 3.3, 0.0), Vector3(8.0, 0.6, 6.0), SNOW)
	return LowPoly.finish(surface)


## Rows of posts where a platoon's part of a trench is, left out where there are gaps in the wire.
static func build_posts(part: Transform3D, width: float, gaps: PackedFloat32Array) -> ArrayMesh:
	var surface := LowPoly.begin()
	for at in posts(width, gaps):
		LowPoly.add_box(surface, drawn(part, at, 0.5), Vector3(0.12, 1.0, 0.12), LOG)
	return LowPoly.finish(surface)


## Where something in front of a part of a trench is drawn, this far above the ground.
static func drawn(part: Transform3D, at: Vector2, above: float) -> Vector3:
	var place := part * Vector3(at.x, 0.0, at.y)
	return Vector3(place.x, WarSession.ground_height(Vector2(place.x, place.z)) + above, place.z)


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
