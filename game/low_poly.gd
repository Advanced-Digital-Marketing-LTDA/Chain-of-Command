class_name LowPoly
## Shared pieces for meshes built in code.


static func begin() -> SurfaceTool:
	var surface := SurfaceTool.new()
	surface.begin(Mesh.PRIMITIVE_TRIANGLES)
	surface.set_smooth_group(-1)
	return surface


## A cone standing around the Y axis. It becomes a bowl if the top is below the bottom.
static func add_cone(surface: SurfaceTool, sides: int, bottom: float, top: float, radius: float, color: Color) -> void:
	surface.set_color(color)
	for side in sides:
		surface.add_vertex(rim(side, sides, bottom, radius))
		surface.add_vertex(Vector3(0.0, top, 0.0))
		surface.add_vertex(rim(side + 1, sides, bottom, radius))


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


static func rim(side: int, sides: int, height: float, radius: float) -> Vector3:
	var angle := TAU * side / sides
	return Vector3(cos(angle) * radius, height, -sin(angle) * radius)


static func finish(surface: SurfaceTool) -> ArrayMesh:
	surface.generate_normals()
	var material := StandardMaterial3D.new()
	material.vertex_color_use_as_albedo = true
	material.vertex_color_is_srgb = true
	material.roughness = 1.0
	surface.set_material(material)
	return surface.commit()
