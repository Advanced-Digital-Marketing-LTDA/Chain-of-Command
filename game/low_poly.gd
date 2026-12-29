class_name LowPoly
## Shared pieces for meshes built in code.


static func begin() -> SurfaceTool:
	var surface := SurfaceTool.new()
	surface.begin(Mesh.PRIMITIVE_TRIANGLES)
	surface.set_smooth_group(-1)
	return surface


static func add_box(surface: SurfaceTool, center: Vector3, size: Vector3, color: Color) -> void:
	surface.set_color(color)
	for axis in 3:
		for direction: float in [-1.0, 1.0]:
			var out := Vector3.ZERO
			out[axis] = direction
			var across := Vector3.ZERO
			across[(axis + 1) % 3] = direction
			var along := Vector3.ZERO
			along[(axis + 2) % 3] = 1.0
			for corner: Vector2 in [Vector2(-1, -1), Vector2(1, 1), Vector2(1, -1), Vector2(-1, -1), Vector2(-1, 1), Vector2(1, 1)]:
				surface.add_vertex(center + (out + across * corner.x + along * corner.y) * size / 2.0)


static func finish(surface: SurfaceTool) -> ArrayMesh:
	surface.generate_normals()
	var material := StandardMaterial3D.new()
	material.vertex_color_use_as_albedo = true
	material.vertex_color_is_srgb = true
	material.roughness = 1.0
	surface.set_material(material)
	return surface.commit()
