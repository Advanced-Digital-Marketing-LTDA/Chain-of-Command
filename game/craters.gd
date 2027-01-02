class_name Craters
extends MultiMeshInstance3D
## The craters that shells have left, and the trees that they have broken. The ground is open above each crater, so that
## what is below it can be seen.

## The picture that says where the ground is open covers so many metres to each side, with so many pixels for each.
const SIDE := 256
const A_METRE := 4
## It is made anew once the player is this far from its middle, in metres.
const FOLLOWS := 50.0
## The ground is open up to this part of the radius of a crater, where its heaped earth covers the edge, and dirty up
## to this part.
const OPEN := 1.05
const DIRTY := 2.8
## How bright the picture is where the ground is as dirty as can be. Where it is open it is white.
const DIRT := 0.8

## The craters that are in the picture, as they came.
var _shown: PackedFloat32Array = []
var _corner := Vector2.ZERO
var _tree_models := LandMesh.tree_models()
var _lying_trees: Array[MultiMeshInstance3D] = []
var _snags := _many(Models.mesh("snag"))
var _holes: Dictionary[int, Image] = {}
var _dirt: Dictionary[int, Image] = {}


func _init() -> void:
	multimesh = MultiMesh.new()
	multimesh.transform_format = MultiMesh.TRANSFORM_3D
	multimesh.mesh = Models.mesh("crater")
	for model in _tree_models.size():
		var trees := _many(_tree_models[model])
		LandMesh.limit(trees, model, BattlefieldView.BRANCHES_WITHIN)
		_lying_trees.append(trees)
	_open_the_ground(Vector2.ZERO)


## `craters` is the buffer of a MultiMesh with all of those around this place. Returns whether the picture is a new one.
func show_craters(craters: PackedFloat32Array, around: Vector2) -> bool:
	var middle := _corner + Vector2.ONE * SIDE / 2.0
	if craters == _shown and around.distance_to(middle) < FOLLOWS:
		return false
	_shown = craters
	multimesh.instance_count = craters.size() / BattlefieldView.PLACE
	if not craters.is_empty():
		multimesh.buffer = craters
	_open_the_ground(around)
	return true


## The broken trees around the same place, as `WarSession.felled_trees()` describes them.
func show_felled_trees(felled: Dictionary) -> void:
	var picture := Image.create_empty(SIDE * A_METRE, SIDE * A_METRE, false, Image.FORMAT_L8)
	for stood: Vector2 in felled.stood:
		picture.fill_rect(Rect2i(((stood - _corner) * A_METRE).floor() - Vector2.ONE, Vector2i.ONE * 3), Color.WHITE)
	RenderingServer.global_shader_parameter_set("felled", ImageTexture.create_from_image(picture))
	for model in _lying_trees.size():
		_fill(_lying_trees[model], felled.pines if LandMesh.is_a_pine(model) else felled.spruces)
	_fill(_snags, felled.snags)


func _many(mesh: Mesh) -> MultiMeshInstance3D:
	var all := MultiMeshInstance3D.new()
	all.multimesh = MultiMesh.new()
	all.multimesh.transform_format = MultiMesh.TRANSFORM_3D
	all.multimesh.mesh = mesh
	add_child(all)
	return all


func _fill(all: MultiMeshInstance3D, buffer: PackedFloat32Array) -> void:
	all.multimesh.instance_count = buffer.size() / BattlefieldView.PLACE
	if not buffer.is_empty():
		all.multimesh.buffer = buffer


func _open_the_ground(around: Vector2) -> void:
	var picture := Image.create_empty(SIDE * A_METRE, SIDE * A_METRE, false, Image.FORMAT_LA8)
	picture.fill(Color.BLACK)
	_corner = (around - Vector2.ONE * SIDE / 2.0).floor()
	for is_open: bool in [false, true]:
		for start in range(0, _shown.size(), BattlefieldView.PLACE):
			# The first and the third row of its basis are as long as its radius.
			var radius := Vector2(_shown[start], _shown[start + 2]).length()
			var disc := _disc(radius * OPEN, _holes, _is_inside) if is_open else _disc(radius * DIRTY, _dirt, _is_dirty)
			var at := (Vector2(_shown[start + 3], _shown[start + 11]) - _corner) * A_METRE - Vector2(disc.get_size()) / 2.0
			picture.blend_rect(disc, Rect2i(Vector2i.ZERO, disc.get_size()), at.round())
	RenderingServer.global_shader_parameter_set("craters", ImageTexture.create_from_image(picture))
	RenderingServer.global_shader_parameter_set("craters_from", Vector3(_corner.x, _corner.y, SIDE))


## A disc of so many metres to each side of its middle. `color_at` says what is at each place in it, which is given in
## parts of its radius.
func _disc(radius: float, known: Dictionary[int, Image], color_at: Callable) -> Image:
	var wide := ceili(radius * A_METRE * 2.0)
	if not known.has(wide):
		var disc := Image.create_empty(wide, wide, false, Image.FORMAT_LA8)
		for column in wide:
			for row in wide:
				disc.set_pixel(column, row, color_at.call(Vector2(column + 0.5, row + 0.5) * 2.0 / wide - Vector2.ONE))
		known[wide] = disc
	return known[wide]


static func _is_inside(at: Vector2) -> Color:
	return Color(Color.WHITE, 1.0 if at.length() <= 1.0 else 0.0)


## Shells throw the earth out in streaks.
static func _is_dirty(at: Vector2) -> Color:
	var angle := at.angle()
	var reaches := 0.78 + 0.13 * sin(5.0 * angle + 1.0) + 0.09 * sin(11.0 * angle)
	return Color(DIRT, DIRT, DIRT, 1.0 - smoothstep(0.4, 1.0, at.length() / reaches))
