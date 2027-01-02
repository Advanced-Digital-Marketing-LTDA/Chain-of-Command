class_name Craters
extends MultiMeshInstance3D
## The craters that shells have left. The ground is open above each of them, so that what is below it can be seen.

## The picture that says where the ground is open covers so many metres to each side, with so many pixels for each.
const SIDE := 256
const A_METRE := 4
## The ground is open up to this part of the radius of a crater. Its heaped earth covers the edge.
const OPEN := 0.95

## Where they were when the picture was made.
var _shown: Array[Transform3D] = []
var _round: Dictionary[int, Image] = {}
var _white := Image.create_empty(64, 64, false, Image.FORMAT_LA8)


func _init() -> void:
	multimesh = MultiMesh.new()
	multimesh.transform_format = MultiMesh.TRANSFORM_3D
	multimesh.mesh = Models.mesh("crater")
	_white.fill(Color.WHITE)
	_open_the_ground([])


func show_craters(craters: Array[Transform3D]) -> void:
	if craters == _shown:
		return
	multimesh.instance_count = craters.size()
	for index in craters.size():
		multimesh.set_instance_transform(index, craters[index])
	_open_the_ground(craters)


func _open_the_ground(craters: Array[Transform3D]) -> void:
	_shown = craters
	var open := Image.create_empty(SIDE * A_METRE, SIDE * A_METRE, false, Image.FORMAT_LA8)
	var middle := Vector2.ZERO
	for crater in craters:
		middle += Vector2(crater.origin.x, crater.origin.z) / craters.size()
	var corner := (middle - Vector2.ONE * SIDE / 2.0).floor()
	for crater in craters:
		var hole := _hole(crater.basis.x.slide(Vector3.UP).length() * OPEN)
		var at := (Vector2(crater.origin.x, crater.origin.z) - corner) * A_METRE - Vector2(hole.get_size()) / 2.0
		open.blit_rect_mask(_white, hole, Rect2i(Vector2i.ZERO, hole.get_size()), at.round())
	RenderingServer.global_shader_parameter_set("craters", ImageTexture.create_from_image(open))
	RenderingServer.global_shader_parameter_set("craters_from", Vector3(corner.x, corner.y, SIDE))


## A disc of so many metres to each side of its middle.
func _hole(radius: float) -> Image:
	var wide := roundi(radius * A_METRE * 2.0)
	if not _round.has(wide):
		var hole := Image.create_empty(wide, wide, false, Image.FORMAT_LA8)
		for column in wide:
			for row in wide:
				if Vector2(column + 0.5, row + 0.5).distance_to(Vector2.ONE * wide / 2.0) <= wide / 2.0:
					hole.set_pixel(column, row, Color.WHITE)
		_round[wide] = hole
	return _round[wide]
