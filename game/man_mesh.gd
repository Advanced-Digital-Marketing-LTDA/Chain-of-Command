class_name ManMesh
## A low-poly soldier 1.8 metres tall, standing on the origin and facing -z with a rifle.

const SNOWSUIT := Color(0.8, 0.84, 0.9)
const GREATCOAT := Color(0.36, 0.3, 0.2)
const HELMET := Color(0.27, 0.31, 0.2)
const LEADER_HAT := Color(0.75, 0.2, 0.16)
const SKIN := Color(0.78, 0.58, 0.46)
const LEATHER := Color(0.16, 0.12, 0.1)
const WOOD := Color(0.3, 0.19, 0.11)


## A Runner has a map case at his side, so that he can be told from the others.
static func build(clothes: Color, headgear: Color, runs := false) -> ArrayMesh:
	var surface := LowPoly.begin()
	for side: float in [-1.0, 1.0]:
		LowPoly.add_box(surface, Vector3(0.13 * side, 0.2, 0.0), Vector3(0.18, 0.4, 0.28), LEATHER)
		LowPoly.add_box(surface, Vector3(0.33 * side, 1.12, -0.1), Vector3(0.15, 0.55, 0.3), clothes)
	LowPoly.add_box(surface, Vector3(0.0, 0.62, 0.0), Vector3(0.52, 0.55, 0.38), clothes)
	LowPoly.add_box(surface, Vector3(0.0, 1.15, 0.0), Vector3(0.5, 0.6, 0.3), clothes)
	LowPoly.add_box(surface, Vector3(0.0, 1.17, -0.17), Vector3(0.5, 0.08, 0.06), LEATHER)
	LowPoly.add_box(surface, Vector3(0.0, 1.56, 0.0), Vector3(0.24, 0.24, 0.26), SKIN)
	LowPoly.add_box(surface, Vector3(0.0, 1.71, 0.03), Vector3(0.32, 0.18, 0.36), headgear)
	LowPoly.add_box(surface, Vector3(0.16, 1.08, -0.5), Vector3(0.07, 0.09, 1.2), WOOD)
	if runs:
		LowPoly.add_box(surface, Vector3(0.0, 1.18, 0.0), Vector3(0.54, 0.09, 0.34), WOOD)
		LowPoly.add_box(surface, Vector3(-0.32, 0.78, 0.1), Vector3(0.12, 0.34, 0.42), WOOD)
	return LowPoly.finish(surface)
