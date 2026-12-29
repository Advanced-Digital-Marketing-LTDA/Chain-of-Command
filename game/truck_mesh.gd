class_name TruckMesh
## A low-poly truck of the size of a GAZ-AA, standing on the origin and facing -z.

const WHITE := Color(0.82, 0.84, 0.85)
const GREEN := Color(0.24, 0.3, 0.18)
const TYRE := Color(0.1, 0.1, 0.1)
const CANVAS := Color(0.55, 0.52, 0.42)
const GLASS := Color(0.2, 0.25, 0.3)


## The Finns paint theirs white in winter.
static func build(is_white: bool) -> ArrayMesh:
	var surface := LowPoly.begin()
	var paint := WHITE if is_white else GREEN
	for side: float in [-1.0, 1.0]:
		for along: float in [-1.7, 1.3]:
			LowPoly.add_box(surface, Vector3(0.8 * side, 0.4, along), Vector3(0.25, 0.8, 0.8), TYRE)
	LowPoly.add_box(surface, Vector3(0.0, 0.75, 0.0), Vector3(1.0, 0.2, 5.0), TYRE)
	LowPoly.add_box(surface, Vector3(0.0, 1.15, -1.95), Vector3(1.1, 0.7, 1.1), paint)
	LowPoly.add_box(surface, Vector3(0.0, 1.45, -0.85), Vector3(1.6, 1.3, 1.1), paint)
	LowPoly.add_box(surface, Vector3(0.0, 1.75, -1.42), Vector3(1.3, 0.45, 0.06), GLASS)
	LowPoly.add_box(surface, Vector3(0.0, 1.05, 1.1), Vector3(1.9, 0.4, 2.7), paint)
	LowPoly.add_box(surface, Vector3(0.0, 1.75, 1.1), Vector3(1.8, 1.0, 2.6), CANVAS)
	return LowPoly.finish(surface)
