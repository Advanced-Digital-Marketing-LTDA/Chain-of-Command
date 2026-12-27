class_name CraterMesh
## A shell hole one metre in radius: dark earth inside a ring of dirty snow.

const SIDES := 9
const EARTH := Color(0.2, 0.16, 0.14)
const DIRTY_SNOW := Color(0.52, 0.5, 0.5)


static func build() -> ArrayMesh:
	var surface := LowPoly.begin()
	LowPoly.add_cone(surface, SIDES, 0.01, 0.14, 1.0, DIRTY_SNOW)
	LowPoly.add_cone(surface, SIDES, 0.13, 0.12, 0.66, EARTH)
	return LowPoly.finish(surface)
