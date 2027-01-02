class_name LowPoly
## Shared pieces for meshes built in code.


static func begin() -> SurfaceTool:
	var surface := SurfaceTool.new()
	surface.begin(Mesh.PRIMITIVE_TRIANGLES)
	surface.set_smooth_group(-1)
	return surface


## A color on one of the surfaces of art/textures.py, whose number is kept in its alpha.
static func paint(color: Color, surface: int) -> Color:
	return Color(color.srgb_to_linear(), surface / 15.0)


static func add_box(surface: SurfaceTool, center: Vector3, size: Vector3, color: Color) -> void:
	surface.set_color(color)
	# The grain runs along it.
	var longest := size.max_axis_index()
	for axis in 3:
		for direction: float in [-1.0, 1.0]:
			var out := Vector3.ZERO
			out[axis] = direction
			var across := Vector3.ZERO
			across[(axis + 1) % 3] = direction
			var along := Vector3.ZERO
			along[(axis + 2) % 3] = 1.0
			for corner: Vector2 in [Vector2(-1, -1), Vector2(1, 1), Vector2(1, -1), Vector2(-1, -1), Vector2(-1, 1), Vector2(1, 1)]:
				var place := center + (out + across * corner.x + along * corner.y) * size / 2.0
				var others: Array = [0, 1, 2].filter(func(it: int) -> bool: return it != axis)
				if others[0] == longest:
					others.reverse()
				surface.set_uv(Vector2(place[others[0]], place[others[1]]))
				surface.add_vertex(place)


static func finish(surface: SurfaceTool) -> ArrayMesh:
	surface.generate_normals()
	surface.generate_tangents()
	var material := ShaderMaterial.new()
	material.shader = preload("res://painted.gdshader")
	surface.set_material(material)
	return surface.commit()
