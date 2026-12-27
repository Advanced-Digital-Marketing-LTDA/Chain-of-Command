class_name SpruceMesh
## A low-poly, snow-covered spruce, one metre tall and standing on the origin.

const SIDES := 7
const TRUNK := Color(0.24, 0.17, 0.13)
const NEEDLES := Color(0.13, 0.24, 0.2)
const SNOW := Color(0.93, 0.96, 1.0)


static func build() -> ArrayMesh:
	var surface := LowPoly.begin()
	LowPoly.add_cone(surface, SIDES, 0.0, 0.3, 0.035, TRUNK)
	for tier: Vector3 in [Vector3(0.14, 0.58, 0.24), Vector3(0.36, 0.8, 0.18), Vector3(0.6, 1.0, 0.12)]:
		LowPoly.add_cone(surface, SIDES, tier.x, tier.y, tier.z, NEEDLES)
		LowPoly.add_cone(surface, SIDES, lerpf(tier.x, tier.y, 0.3), tier.y + 0.01, tier.z * 0.74, SNOW)
	return LowPoly.finish(surface)
