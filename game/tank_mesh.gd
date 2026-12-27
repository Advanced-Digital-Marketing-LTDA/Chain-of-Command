class_name TankMesh
## A low-poly light tank the size of a T-26, standing on the origin and facing -z.

const PAINT := Color(0.24, 0.3, 0.18)
const ROOF := Color(0.31, 0.37, 0.23)
const TRACK := Color(0.12, 0.12, 0.12)
const BURNT := Color(0.13, 0.11, 0.1)
const RUST := Color(0.3, 0.17, 0.11)


static func build() -> ArrayMesh:
	return _build(PAINT, ROOF)


static func build_wreck() -> ArrayMesh:
	return _build(BURNT, RUST)


static func _build(paint: Color, roof: Color) -> ArrayMesh:
	var surface := LowPoly.begin()
	for side: float in [-1.0, 1.0]:
		LowPoly.add_box(surface, Vector3(1.0 * side, 0.45, 0.0), Vector3(0.42, 0.9, 4.6), TRACK)
	LowPoly.add_box(surface, Vector3(0.0, 0.7, 0.0), Vector3(1.6, 0.7, 4.3), paint)
	LowPoly.add_box(surface, Vector3(0.0, 1.25, 0.3), Vector3(2.2, 0.5, 2.6), paint)
	LowPoly.add_box(surface, Vector3(0.0, 1.85, 0.2), Vector3(1.4, 0.7, 1.5), roof)
	LowPoly.add_box(surface, Vector3(0.0, 1.85, -1.3), Vector3(0.14, 0.14, 1.6), TRACK)
	return LowPoly.finish(surface)
