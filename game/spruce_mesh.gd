class_name SpruceMesh
## A low-poly, snow-covered spruce, one metre tall and standing on the origin.

const SIDES := 7
const TRUNK := Color(0.24, 0.17, 0.13)
const NEEDLES := Color(0.13, 0.24, 0.2)
const SNOW := Color(0.93, 0.96, 1.0)


static func build() -> ArrayMesh:
	var surface := SurfaceTool.new()
	surface.begin(Mesh.PRIMITIVE_TRIANGLES)
	surface.set_smooth_group(-1)
	_add_cone(surface, 0.0, 0.3, 0.035, TRUNK)
	for tier: Vector3 in [Vector3(0.14, 0.58, 0.24), Vector3(0.36, 0.8, 0.18), Vector3(0.6, 1.0, 0.12)]:
		_add_cone(surface, tier.x, tier.y, tier.z, NEEDLES)
		_add_cone(surface, lerpf(tier.x, tier.y, 0.3), tier.y + 0.01, tier.z * 0.74, SNOW)
	surface.generate_normals()
	var material := StandardMaterial3D.new()
	material.vertex_color_use_as_albedo = true
	material.vertex_color_is_srgb = true
	material.roughness = 1.0
	surface.set_material(material)
	return surface.commit()


static func _add_cone(surface: SurfaceTool, bottom: float, top: float, radius: float, color: Color) -> void:
	surface.set_color(color)
	for side in SIDES:
		surface.add_vertex(_rim(side, bottom, radius))
		surface.add_vertex(Vector3(0.0, top, 0.0))
		surface.add_vertex(_rim(side + 1, bottom, radius))


static func _rim(side: int, height: float, radius: float) -> Vector3:
	var angle := TAU * side / SIDES
	return Vector3(cos(angle) * radius, height, -sin(angle) * radius)
