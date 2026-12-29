class_name LandMesh
## The ground of the whole sector in square pieces, exactly as the map draws it: woods, fields, bogs,
## ice, roads and rivers, and how high it is. It is measured in metres with north towards +z and east
## towards -x.

## How wide a piece is, in metres. Each metre is one pixel of its picture.
const SIDE := 100
## Heights are taken this far apart, in metres.
const APART := 10
## For woods, open ground, swamp, ice, villages, roads and rivers.
const COLORS: Array[Color] = [
	Color(0.8, 0.84, 0.87),
	Color(0.91, 0.93, 0.96),
	Color(0.66, 0.66, 0.54),
	Color(0.56, 0.72, 0.86),
	Color(0.82, 0.79, 0.75),
	Color(0.55, 0.46, 0.38),
	Color(0.44, 0.62, 0.8),
]


## The piece with this south-western corner on the map. `drifts` are the slopes of the snow on it.
static func build(corner: Vector2i, drifts: Texture2D) -> ArrayMesh:
	var count := SIDE / APART + 1
	var heights := WarSession.ground_heights(corner, APART, count)
	var surface := SurfaceTool.new()
	surface.begin(Mesh.PRIMITIVE_TRIANGLES)
	for north in count:
		for east in count:
			var part := Vector2(east, north) / (count - 1)
			surface.set_uv(Vector2(part.x, 1.0 - part.y))
			surface.add_vertex(Vector3(-corner.x - east * APART, heights[north * count + east], corner.y + north * APART))
	for north in count - 1:
		for east in count - 1:
			var here := north * count + east
			for index: int in [here, here + count, here + 1, here + 1, here + count, here + count + 1]:
				surface.add_index(index)
	surface.generate_normals()
	surface.set_material(_material(corner, drifts))
	return surface.commit()


static func _material(corner: Vector2i, drifts: Texture2D) -> ShaderMaterial:
	var pixels := WarSession.ground_picture(corner, SIDE, PackedColorArray(COLORS))
	var picture := Image.create_from_data(SIDE, SIDE, false, Image.FORMAT_RGB8, pixels)
	var material := ShaderMaterial.new()
	material.shader = preload("res://snow.gdshader")
	material.set_shader_parameter("ground", ImageTexture.create_from_image(picture))
	material.set_shader_parameter("drifts", drifts)
	return material
