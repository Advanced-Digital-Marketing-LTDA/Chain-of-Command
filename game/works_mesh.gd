class_name WorksMesh
## What the platoon has dug and built: the trench, the barbed wire and the bunkers.

const EARTH := Color(0.3, 0.25, 0.21)
const SNOW := Color(0.86, 0.9, 0.96)
const LOG := Color(0.33, 0.23, 0.15)
const DARK := Color(0.07, 0.06, 0.06)
const POSTS_APART := 3.0


## The corners are those of the ground that counts as trench.
static func build_trench(corners: PackedVector2Array) -> ArrayMesh:
	var surface := LowPoly.begin()
	var middle := (corners[0] + corners[1]) / 2.0
	var size := corners[1] - corners[0]
	LowPoly.add_box(surface, Vector3(middle.x, 0.0, middle.y), Vector3(size.x, 0.04, size.y), EARTH)
	for z: float in [corners[0].y, corners[1].y]:
		LowPoly.add_box(surface, Vector3(middle.x, 0.15, z), Vector3(size.x, 0.4, 0.5), SNOW)
	return LowPoly.finish(surface)


## Low, long and covered in snow, with a dark slit to shoot from. It faces -z.
static func build_bunker() -> ArrayMesh:
	var surface := LowPoly.begin()
	LowPoly.add_box(surface, Vector3(0.0, 0.7, 0.0), Vector3(4.6, 1.4, 3.6), LOG)
	LowPoly.add_box(surface, Vector3(0.0, 1.55, 0.0), Vector3(5.2, 0.4, 4.2), SNOW)
	LowPoly.add_box(surface, Vector3(0.0, 0.95, -1.8), Vector3(2.6, 0.35, 0.1), DARK)
	return LowPoly.finish(surface)


static func build_ruin() -> ArrayMesh:
	var surface := LowPoly.begin()
	LowPoly.add_box(surface, Vector3(0.0, 0.2, 0.0), Vector3(4.6, 0.4, 3.6), DARK)
	for side: float in [-1.0, 1.0]:
		LowPoly.add_box(surface, Vector3(2.0 * side, 0.5, 0.4 * side), Vector3(0.5, 1.0, 3.0), LOG)
		LowPoly.add_box(surface, Vector3(0.7 * side, 0.5, 0.9 * side), Vector3(0.35, 0.35, 3.4), LOG)
	return LowPoly.finish(surface)


## Rows of posts, left out where tanks have flattened them.
static func build_posts(corners: PackedVector2Array, gaps: PackedFloat32Array) -> ArrayMesh:
	var surface := LowPoly.begin()
	for at in posts(corners, gaps):
		LowPoly.add_box(surface, Vector3(at.x, 0.5, at.y), Vector3(0.12, 1.0, 0.12), LOG)
	return LowPoly.finish(surface)


static func posts(corners: PackedVector2Array, gaps: PackedFloat32Array) -> PackedVector2Array:
	var standing: PackedVector2Array = []
	for z: float in [corners[0].y, corners[1].y]:
		for post in roundi((corners[1].x - corners[0].x) / POSTS_APART) + 1:
			var x := corners[0].x + post * POSTS_APART
			if not _is_flat(x, gaps):
				standing.append(Vector2(x, z))
	return standing


## The two ends of each strand between neighbouring posts, straight along a row or across to the other.
static func strands(corners: PackedVector2Array, gaps: PackedFloat32Array) -> PackedVector2Array:
	var ends: PackedVector2Array = []
	var standing := posts(corners, gaps)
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
