class_name LandMesh
## The ground of the whole sector in square pieces, exactly as the map draws it: woods, fields, bogs,
## ice, roads and rivers, and how high it is. It is measured in metres with north towards +z and east
## towards -x.

## How wide a piece is, in metres. Each metre is one pixel of its picture.
const SIDE := 100
## Heights are taken this far apart, in metres.
const APART := 4
## Pixels for each metre of the picture that says where the ground is open, and how far a hole reaches, in metres.
const HOLES_A_METRE := 4
const HOLE := 0.85
## What lies on the ground, for woods, open ground, swamp, ice, villages, roads and rivers: in red how trodden the
## snow is, up to bare earth, in green how icy, and in blue how much grows through it.
const GROUNDS: Array[Color] = [
	Color(0.0, 0.0, 0.3),
	Color(0.0, 0.0, 0.0),
	Color(0.0, 0.0, 0.9),
	Color(0.0, 1.0, 0.0),
	Color(0.4, 0.0, 0.1),
	Color(0.75, 0.0, 0.0),
	Color(0.0, 1.0, 0.0),
]

## Each kind of tree close by, a little further off and as a picture far away. Up to so many metres each needle branch
## of it is there.
const TREES: Array[String] = ["spruce", "spruce_mid", "spruce_far", "pine", "pine_mid", "pine_far"]
const TREES_A_KIND := 3
const ALL_BRANCHES_WITHIN := 60.0
## What lies on the ground, in the order that it comes in, and from how far off it is seen, in metres.
const LYING: Array[String] = ["boulder", "stump", "fallen_trunk"]
const LYING_SEEN_WITHIN := 300.0
static var _lying_models: Array[Mesh] = []


static func tree_models() -> Array[Mesh]:
	var models: Array[Mesh] = []
	models.assign(TREES.map(Models.tree))
	return models


static func is_a_pine(tree_model: int) -> bool:
	return tree_model >= TREES_A_KIND


## Every tree is there as each model of its kind, and only one of them is drawn, by how far off it is. Beyond
## `branches_within` metres that is the picture.
static func limit(trees: MultiMeshInstance3D, tree_model: int, branches_within: float) -> void:
	var ends: Array[float] = [0.0, ALL_BRANCHES_WITHIN, branches_within, 0.0]
	trees.visibility_range_begin = ends[tree_model % TREES_A_KIND]
	trees.visibility_range_end = ends[tree_model % TREES_A_KIND + 1]


## All boulders, all stumps or all fallen trunks of a piece.
static func lying(kind: int, places: PackedFloat32Array) -> MultiMeshInstance3D:
	if _lying_models.is_empty():
		_lying_models.assign(LYING.map(Models.mesh))
	var copies := MultiMesh.new()
	copies.transform_format = MultiMesh.TRANSFORM_3D
	copies.mesh = _lying_models[kind]
	copies.instance_count = places.size() / 12
	copies.buffer = places
	var all := MultiMeshInstance3D.new()
	all.multimesh = copies
	all.visibility_range_end = LYING_SEEN_WITHIN
	return all


## The piece with this south-western corner on the map.
static func build(corner: Vector2i) -> ArrayMesh:
	var count := SIDE / APART + 1
	var heights := WarSession.ground_heights(corner, APART, count)
	var surface := SurfaceTool.new()
	surface.begin(Mesh.PRIMITIVE_TRIANGLES)
	var on_the_picture := uvs()
	for north in count:
		for east in count:
			surface.set_uv(on_the_picture[north * count + east])
			surface.add_vertex(Vector3(-corner.x - east * APART, heights[north * count + east], corner.y + north * APART))
	for index in indices():
		surface.add_index(index)
	surface.generate_normals()
	surface.set_material(material(WarSession.ground_picture(corner, SIDE, PackedColorArray(GROUNDS))))
	return surface.commit()


## Snow over a picture of the ground with one pixel for each metre.
static func material(pixels: PackedByteArray) -> ShaderMaterial:
	var picture := Image.create_from_data(SIDE, SIDE, false, Image.FORMAT_RGB8, pixels)
	var snow := ShaderMaterial.new()
	snow.shader = preload("res://snow.gdshader")
	snow.set_shader_parameter("ground", ImageTexture.create_from_image(picture))
	return snow


## Cuts holes of about a metre into the ground of a piece, for what is dug into it. `places` are measured from its
## north-western corner, to the east and to the south.
static func open_ground(ground: ShaderMaterial, places: PackedVector2Array) -> void:
	var holes := Image.create_empty(SIDE * HOLES_A_METRE, SIDE * HOLES_A_METRE, false, Image.FORMAT_L8)
	for place in places:
		var middle := place * HOLES_A_METRE
		for column in range(floori(middle.x) - HOLES_A_METRE, floori(middle.x) + HOLES_A_METRE + 1):
			for row in range(floori(middle.y) - HOLES_A_METRE, floori(middle.y) + HOLES_A_METRE + 1):
				var pixel := Vector2i(column, row)
				if Rect2i(Vector2i.ZERO, holes.get_size()).has_point(pixel):
					var open := clampf(HOLE * HOLES_A_METRE - (Vector2(pixel) + Vector2.ONE * 0.5).distance_to(middle) + 0.5, 0.0, 1.0)
					holes.set_pixelv(pixel, Color(maxf(open, holes.get_pixelv(pixel).r), 0.0, 0.0))
	ground.set_shader_parameter("holes", ImageTexture.create_from_image(holes))


## Where each corner of a square of ground is on its picture, with so many heights on each side.
static func uvs(count := SIDE / APART + 1) -> PackedVector2Array:
	var places: PackedVector2Array = []
	for north in count:
		for east in count:
			places.append(Vector2(east, count - 1 - north) / (count - 1))
	return places


## The corners of its triangles.
static func indices(count := SIDE / APART + 1) -> PackedInt32Array:
	var corners: PackedInt32Array = []
	for north in count - 1:
		for east in count - 1:
			var here := north * count + east
			corners.append_array([here, here + count, here + 1, here + 1, here + count, here + count + 1])
	return corners
