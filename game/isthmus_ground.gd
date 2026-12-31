class_name IsthmusGround
extends Node3D
## The ground of the Isthmus around someone, with what stands on it: trees, houses, bunkers, trenches and barbed
## wire. It is prepared in the background, and drawn from a point nearby.

## Pieces of ground whose middles are this close are loaded, in metres, and go again beyond `KEEPS_WITHIN`. The
## haze hides everything before the first of them ends.
const LOADS_WITHIN := 660.0
const KEEPS_WITHIN := 800.0
## Pieces that go into the picture in one frame.
const PIECES_A_FRAME := 2
## Trenches and barbed wire are built this close, and go again a little further off.
const WORKS_WITHIN := 600.0
const WORKS_KEPT_WITHIN := 700.0
## What has to come and go is looked at again after so many metres.
const LOOKS_AFTER := 10.0
## The colors of `LandMesh` and one for railways.
const RAILWAY := Color(0.36, 0.33, 0.31)
const STRAND := Color(0.12, 0.1, 0.1)
const STRANDS_ABOVE := 0.8
## Bunkers and barbed wire this close to the middle of a field belong to it, in metres.
const BY_OTHERS_WITHIN := 130.0

## Trees this close to someone's eyes have all their branches, in metres.
var branches_within := BattlefieldView.BRANCHES_WITHIN:
	set(within):
		if within == branches_within:
			return
		branches_within = within
		for piece: MeshInstance3D in _pieces.values():
			for model in _tree_models.size():
				_limit(piece.get_child(model), model)
## The middles of the fields where someone else draws the barbed wire and the bunkers, on the map.
var drawn_by_others: PackedVector2Array = []

var _walk: IsthmusWalk
var _drifts := NoiseShapes.texture(512, 7.0, true)
var _tree_models: Array[Mesh] = [Models.mesh("spruce"), Models.mesh("spruce_far"), Models.mesh("pine"), Models.mesh("pine_far")]
var _house := Models.mesh("house")
var _bunker := Models.mesh("bunker")
## They are the same for every piece.
var _uvs := LandMesh.uvs()
var _indices := LandMesh.indices()
var _colors := PackedColorArray(LandMesh.COLORS + [RAILWAY])
var _pieces: Dictionary[Vector2i, MeshInstance3D] = {}
## Trenches and barbed wire: where the middle of each is on the map, how to build it, and those that are built.
var _works_at: PackedVector2Array = []
var _works: Array[Callable] = []
## The barbed wire comes after the trenches.
var _first_field := 0
var _built: Dictionary[int, Node3D] = {}
var _to_build: Array[int] = []
var _looked_at := Vector2.INF


func _init(walk: IsthmusWalk) -> void:
	_walk = walk
	_plan_the_works()


## Numbers far from zero are too coarse to draw with, so everything is measured from somewhere near. Returns
## whether that has moved.
func come_closer() -> bool:
	var by := _walk.come_closer()
	if by == Vector3.ZERO:
		return false
	for shown: Node3D in get_children():
		shown.position += by
	return true


## Everything is made anew, and this is drawn by others from now on.
func leave_to_others(fields: PackedVector2Array) -> void:
	if fields == drawn_by_others:
		return
	drawn_by_others = fields
	for piece: MeshInstance3D in _pieces.values():
		piece.queue_free()
	for work: Node3D in _built.values():
		work.queue_free()
	_pieces.clear()
	_built.clear()
	_to_build.clear()
	_looked_at = Vector2.INF


## Where a place on the map is drawn, without its height.
func _drawn(at: Vector2) -> Vector3:
	var from := _walk.measured_from()
	return Vector3(from.x - at.x, 0.0, at.y - from.y)


func load_around(here: Vector2) -> void:
	if here.distance_to(_looked_at) >= LOOKS_AFTER:
		_looked_at = here
		_ask_for_ground(here)
		_plan_what_to_build(here)
	for _piece in PIECES_A_FRAME:
		var made := _walk.next_piece()
		if made.is_empty():
			break
		if _from_piece(made.corner, here) <= KEEPS_WITHIN:
			_add_piece(made)
	if not _to_build.is_empty():
		var nearest: int = _to_build.pop_back()
		_built[nearest] = _works[nearest].call()
		add_child(_built[nearest])


func _from_piece(corner: Vector2i, here: Vector2) -> float:
	return here.distance_to(Vector2(corner) + Vector2.ONE * IsthmusWalk.side() / 2.0)


func _ask_for_ground(here: Vector2) -> void:
	for corner in _pieces.keys():
		if _from_piece(corner, here) > KEEPS_WITHIN:
			_pieces[corner].queue_free()
			_pieces.erase(corner)
	var side := IsthmusWalk.side()
	var first := Vector2i(((here - Vector2.ONE * LOADS_WITHIN) / side).floor()).max(Vector2i.ZERO)
	var last := Vector2i(((here + Vector2.ONE * LOADS_WITHIN) / side).floor()).min(IsthmusWalk.size() / side - Vector2i.ONE)
	var missing: Array[Vector2i] = []
	for column in range(first.x, last.x + 1):
		for row in range(first.y, last.y + 1):
			var corner := Vector2i(column, row) * side
			if corner not in _pieces and _from_piece(corner, here) <= LOADS_WITHIN:
				missing.append(corner)
	missing.sort_custom(func(one: Vector2i, other: Vector2i) -> bool: return _from_piece(one, here) < _from_piece(other, here))
	var corners: PackedVector2Array = []
	for corner in missing:
		corners.append(corner)
	_walk.ask_for(corners, _colors)


func _add_piece(made: Dictionary) -> void:
	var corner: Vector2i = made.corner
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = made.vertices
	arrays[Mesh.ARRAY_NORMAL] = made.normals
	arrays[Mesh.ARRAY_TEX_UV] = _uvs
	arrays[Mesh.ARRAY_INDEX] = _indices
	var ground := ArrayMesh.new()
	ground.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	ground.surface_set_material(0, LandMesh.material(made.picture, _drifts))
	var piece := MeshInstance3D.new()
	piece.mesh = ground
	piece.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	piece.position = _drawn(corner)
	for index in _tree_models.size():
		piece.add_child(_trees(index, made.pines if index >= 2 else made.spruces))
	for house in _walk.houses(corner, IsthmusWalk.side()):
		piece.add_child(_standing(_house, Transform3D(Basis.IDENTITY, house - piece.position)))
	for bunker in _walk.bunkers(corner, IsthmusWalk.side()):
		var from := _walk.measured_from()
		if _is_drawn_by_others(Vector2(from.x - bunker.origin.x, from.y + bunker.origin.z)):
			continue
		piece.add_child(_standing(_bunker, Transform3D(bunker.basis, bunker.origin - piece.position)))
	_pieces[corner] = piece
	add_child(piece)


## Every tree is there twice, and only one of them is drawn, by how far off it is.
func _trees(model: int, buffer: PackedFloat32Array) -> MultiMeshInstance3D:
	var copies := MultiMesh.new()
	copies.transform_format = MultiMesh.TRANSFORM_3D
	copies.mesh = _tree_models[model]
	copies.instance_count = buffer.size() / BattlefieldView.PLACE
	if not buffer.is_empty():
		copies.buffer = buffer
	var trees := MultiMeshInstance3D.new()
	trees.multimesh = copies
	_limit(trees, model)
	return trees


## The simpler trees stand in for the others far away.
func _limit(trees: MultiMeshInstance3D, model: int) -> void:
	if model % 2 == 1:
		trees.visibility_range_begin = branches_within
	else:
		trees.visibility_range_end = branches_within


func _standing(mesh: Mesh, at: Transform3D) -> MeshInstance3D:
	var one := MeshInstance3D.new()
	one.mesh = mesh
	one.transform = at
	return one


## Trenches and barbed wire are measured from their own first corner, and built once someone comes near.
func _plan_the_works() -> void:
	for trench: PackedVector2Array in IsthmusWalk.trenches():
		var from := trench[0]
		var middles := WorksMesh.steps(Transform2D(0.0, -from) * trench)
		for first in range(0, middles.size() - 1, WorksMesh.STEPS_IN_A_PIECE):
			_works_at.append(from + middles[mini(first + WorksMesh.STEPS_IN_A_PIECE / 2, middles.size() - 1)])
			_works.append(func() -> Node3D:
				var piece := MeshInstance3D.new()
				piece.mesh = WorksMesh.build_piece(middles, first, _height_from(from))
				piece.position = _drawn(from)
				return piece)
	_first_field = _works.size()
	var fields := IsthmusWalk.fields()
	var turns := IsthmusWalk.field_turns()
	var widths := IsthmusWalk.field_widths()
	for index in fields.size():
		_works_at.append(fields[index])
		_works.append(_build_wire.bind(fields[index], turns[index], widths[index]))


## How high the ground is, for something that is drawn so far from a place on the map.
func _height_from(from: Vector2) -> Callable:
	return func(at: Vector2) -> float: return IsthmusWalk.height(from + Vector2(-at.x, at.y))


func _build_wire(field: Vector2, turn: Basis, width: float) -> Node3D:
	var part := Transform3D(turn, Vector3.ZERO)
	var height := _height_from(field)
	var posts := MeshInstance3D.new()
	posts.mesh = WorksMesh.build_posts(part, width, [], height)
	posts.position = _drawn(field)
	var lines := ImmediateMesh.new()
	lines.surface_begin(Mesh.PRIMITIVE_LINES)
	for end in WorksMesh.strands(width, []):
		lines.surface_add_vertex(WorksMesh.drawn(part, end, STRANDS_ABOVE, height))
	lines.surface_end()
	var strands := MeshInstance3D.new()
	strands.mesh = lines
	var dark := StandardMaterial3D.new()
	dark.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	dark.albedo_color = STRAND
	strands.material_override = dark
	posts.add_child(strands)
	return posts


func _is_drawn_by_others(at: Vector2) -> bool:
	for field in drawn_by_others:
		if field.distance_to(at) < BY_OTHERS_WITHIN:
			return true
	return false


func _plan_what_to_build(here: Vector2) -> void:
	for index in _built.keys():
		if _works_at[index].distance_to(here) > WORKS_KEPT_WITHIN:
			_built[index].queue_free()
			_built.erase(index)
	_to_build.clear()
	for index in _works_at.size():
		if _works_at[index].distance_to(here) > WORKS_WITHIN or index in _built:
			continue
		if index < _first_field or not _is_drawn_by_others(_works_at[index]):
			_to_build.append(index)
	_to_build.sort_custom(func(one: int, other: int) -> bool: return _works_at[one].distance_to(here) > _works_at[other].distance_to(here))
