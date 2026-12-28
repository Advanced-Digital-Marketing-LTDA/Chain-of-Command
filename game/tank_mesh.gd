class_name TankMesh
## Low-poly tanks the size of a T-26 and a T-28, standing on the origin and facing -z. The hull and the
## turret are apart, so that the turret can turn.

const PAINT := Color(0.24, 0.3, 0.18)
const ROOF := Color(0.31, 0.37, 0.23)
const TRACK := Color(0.12, 0.12, 0.12)
const BURNT := Color(0.13, 0.11, 0.1)
const RUST := Color(0.3, 0.17, 0.11)


## Whatever there is of a tank, by whether it is a T-28, a turret and a wreck.
static func build(medium: bool, turret: bool, wreck: bool) -> ArrayMesh:
	var surface := LowPoly.begin()
	var paint := BURNT if wreck else PAINT
	var roof := RUST if wreck else ROOF
	if turret and medium:
		_add_turret(surface, Vector3(1.9, 0.8, 2.0), 2.4, 1.9, 0.2, roof)
	elif turret:
		_add_turret(surface, Vector3(1.4, 0.7, 1.5), 1.85, 1.6, 0.14, roof)
	elif medium:
		_add_medium_hull(surface, paint, roof)
	else:
		_add_light_hull(surface, paint)
	return LowPoly.finish(surface)


static func _add_light_hull(surface: SurfaceTool, paint: Color) -> void:
	for side: float in [-1.0, 1.0]:
		LowPoly.add_box(surface, Vector3(1.0 * side, 0.45, 0.0), Vector3(0.42, 0.9, 4.6), TRACK)
	LowPoly.add_box(surface, Vector3(0.0, 0.7, 0.0), Vector3(1.6, 0.7, 4.3), paint)
	LowPoly.add_box(surface, Vector3(0.0, 1.25, 0.3), Vector3(2.2, 0.5, 2.6), paint)


## With a small turret and its machine gun on each side in front.
static func _add_medium_hull(surface: SurfaceTool, paint: Color, roof: Color) -> void:
	for side: float in [-1.0, 1.0]:
		LowPoly.add_box(surface, Vector3(1.2 * side, 0.6, 0.0), Vector3(0.5, 1.2, 7.2), TRACK)
		LowPoly.add_box(surface, Vector3(0.75 * side, 1.75, -1.9), Vector3(0.9, 0.55, 0.9), roof)
		LowPoly.add_box(surface, Vector3(0.75 * side, 1.75, -2.6), Vector3(0.09, 0.09, 0.6), TRACK)
	LowPoly.add_box(surface, Vector3(0.0, 0.95, 0.0), Vector3(1.9, 1.0, 7.0), paint)
	LowPoly.add_box(surface, Vector3(0.0, 1.6, 0.6), Vector3(2.6, 0.8, 4.0), paint)


## The cannon with the machine gun beside it.
static func _add_turret(surface: SurfaceTool, size: Vector3, high: float, barrel: float, thick: float, roof: Color) -> void:
	LowPoly.add_box(surface, Vector3(0.0, high, 0.0), size, roof)
	LowPoly.add_box(surface, Vector3(0.0, high, -(size.z + barrel) / 2.0), Vector3(thick, thick, barrel), TRACK)
	LowPoly.add_box(surface, Vector3(0.35, high, -size.z / 2.0 - 0.25), Vector3(0.08, 0.08, 0.5), TRACK)
