class_name IsthmusGround
extends Node3D
## The ground of the Isthmus around someone, with what stands on it: trees, houses, bunkers, trenches and barbed
## wire. It is prepared in the background, and drawn from a point nearby.

## Pieces of ground whose middles are this close are loaded, in metres, and go again beyond `KEEPS_WITHIN`.
const LOADS_WITHIN := 660.0
const KEEPS_WITHIN := 800.0
## Pieces that go into the picture in one frame.
const PIECES_A_FRAME := 2
## Farther away the ground has large squares without single trees. Below the pieces it lies this deep, in metres,
## which is more than its woods are high.
const FAR_SINKS_BY := 20.0
## For woods, open ground, swamp, ice and villages. The woods there have the color of their trees, and not of the
## snow below them.
const FAR_COLORS: Array[Color] = [Color(0.2, 0.24, 0.23), Color(0.91, 0.93, 0.96), Color(0.66, 0.66, 0.54), Color(0.56, 0.72, 0.86), Color(0.82, 0.79, 0.75)]
## Trenches and barbed wire are built this close, and go again a little further off.
const WORKS_WITHIN := 600.0
const WORKS_KEPT_WITHIN := 700.0
## What has to come and go is looked at again after so many metres.
const LOOKS_AFTER := 10.0
## Gravel, for the ground of `LandMesh`.
const RAILWAY := Color(1.0, 0.0, 0.3)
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
## How far there is ground without single trees around someone, in metres, if there is any.
var reaches_far := 0.0
## The middles of the fields where someone else draws the barbed wire and the bunkers, on the map.
var drawn_by_others: PackedVector2Array = []

var _walk: IsthmusWalk
var _drifts := NoiseShapes.texture(512, 7.0, true)
var _tree_models: Array[Mesh] = [Models.tree("spruce"), Models.tree("spruce_far"), Models.tree("pine"), Models.tree("pine_far")]
var _house := Models.mesh("house")
var _burnt_house := WorksMesh.build_burnt_house()
var _bunker := Models.mesh("bunker")
## They are the same for every piece.
var _uvs := LandMesh.uvs()
var _indices := LandMesh.indices()
var _colors := PackedColorArray(LandMesh.GROUNDS + [RAILWAY])
var _pieces: Dictionary[Vector2i, MeshInstance3D] = {}
## The houses on each of them.
var _houses: Dictionary[Vector2i, Array] = {}
## The squares of the map whose houses burn or have burnt, and whether they still do.
var _fires: Dictionary[Vector2i, bool] = {}
var _fire_width := 1
var _far_uvs := LandMesh.uvs(IsthmusWalk.far_side() / IsthmusWalk.far_apart() + 1)
var _far_colors := PackedColorArray(FAR_COLORS)
var _far_indices := LandMesh.indices(IsthmusWalk.far_side() / IsthmusWalk.far_apart() + 1)
var _far: Dictionary[Vector2i, MeshInstance3D] = {}
## Trenches and barbed wire: where the middle of each is on the map, how to build it, and those that are built.
var _works_at: PackedVector2Array = []
var _works: Array[Callable] = []
## The barbed wire comes after the trenches of the map, and then the trenches that were dug during the war.
var _first_field := 0
var _first_dug := 0
## Both ends of each of those.
var _dug: PackedVector2Array = []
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
	_houses.clear()
	for work: Node3D in _built.values():
		work.queue_free()
	_pieces.clear()
	_built.clear()
	_to_build.clear()
	_looked_at = Vector2.INF


## Shows what men have changed since the war began, as `WarSession.fieldworks()` describes it.
func show_fieldworks(works: Dictionary) -> void:
	if works.trenches != _dug:
		_plan_the_dug_trenches(works.trenches)
	_fire_width = works.fire_width
	var fires: Dictionary[Vector2i, bool] = {}
	for index: int in works.fires.size():
		fires[_fire_square(works.fires[index])] = index < works.burning
	if fires == _fires:
		return
	_fires = fires
	for houses: Array in _houses.values():
		for house: MeshInstance3D in houses:
			house.mesh = _house_at(house.get_meta("at"))


## Where every house stands that burns now.
func burning_houses() -> PackedVector3Array:
	var burning: PackedVector3Array = []
	if not _fires.values().has(true):
		return burning
	for corner in _houses:
		for house: MeshInstance3D in _houses[corner]:
			if _fires.get(_fire_square(house.get_meta("at")), false):
				burning.append(_pieces[corner].position + house.position)
	return burning


func _fire_square(at: Vector2) -> Vector2i:
	return Vector2i((at / _fire_width).floor())


## Only ruins are left where a fire has gone out.
func _house_at(at: Vector2) -> Mesh:
	return _house if _fires.get(_fire_square(at), true) else _burnt_house


## The trenches that were dug before stay as they are, unless this is another war.
func _plan_the_dug_trenches(trenches: PackedVector2Array) -> void:
	if trenches.slice(0, _dug.size()) != _dug:
		for index: int in _built.keys():
			if index >= _first_dug:
				_built[index].queue_free()
				_built.erase(index)
		_works_at.resize(_first_dug)
		_works.resize(_first_dug)
		_dug.clear()
	for end in range(_dug.size(), trenches.size(), 2):
		_plan_a_trench([trenches[end], trenches[end + 1]])
	_dug = trenches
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
		if _from_square(made.corner, IsthmusWalk.side(), here) <= KEEPS_WITHIN:
			_add_piece(made)
	if reaches_far > 0.0:
		_load_far(here)
	if not _to_build.is_empty():
		var nearest: int = _to_build.pop_back()
		_built[nearest] = _works[nearest].call()
		add_child(_built[nearest])


## Waits until all of it is there, so that nothing has to be loaded while someone stays here.
func load_everything_around(here: Vector2) -> void:
	_looked_at = Vector2.INF
	load_around(here)
	while not _to_build.is_empty() or not _missing_pieces(here).is_empty():
		OS.delay_msec(1)
		load_around(here)


func _missing_pieces(here: Vector2) -> PackedVector2Array:
	return _missing(_pieces, IsthmusWalk.side(), here, LOADS_WITHIN, func(corner: Vector2) -> bool: return IsthmusWalk.region_around(corner).has_point(corner))


func _load_far(here: Vector2) -> void:
	var far := _walk.next_far()
	var far_side := IsthmusWalk.far_side()
	if not far.is_empty() and _from_square(far.corner, far_side, here) <= _far_within() + far_side:
		_add_far(far)


## How far off the middle of a square is.
func _from_square(corner: Vector2i, side: int, here: Vector2) -> float:
	return here.distance_to(Vector2(corner) + Vector2.ONE * side / 2.0)


func _ask_for_ground(here: Vector2) -> void:
	var side := IsthmusWalk.side()
	_leave_behind(_pieces, side, here, KEEPS_WITHIN)
	_walk.ask_for(_missing_pieces(here), _colors)
	if reaches_far == 0.0:
		return
	var far_side := IsthmusWalk.far_side()
	_leave_behind(_far, far_side, here, _far_within() + far_side)
	_walk.ask_for_far(_missing(_far, far_side, here, _far_within(), func(_corner: Vector2) -> bool: return true), _far_colors)


## The far ground whose middle is this close is loaded, so that the haze hides everything before it ends.
func _far_within() -> float:
	return reaches_far + IsthmusWalk.far_side() / sqrt(2.0) + LOOKS_AFTER


func _leave_behind(squares: Dictionary[Vector2i, MeshInstance3D], side: int, here: Vector2, kept_within: float) -> void:
	for corner: Vector2i in squares.keys():
		if _from_square(corner, side, here) > kept_within:
			squares[corner].queue_free()
			squares.erase(corner)
			if squares == _pieces:
				_houses.erase(corner)


## The corners of the squares around here that aren't there yet, the nearest first.
func _missing(squares: Dictionary[Vector2i, MeshInstance3D], side: int, here: Vector2, within: float, belongs: Callable) -> PackedVector2Array:
	var first := Vector2i(((here - Vector2.ONE * within) / side).floor())
	var last := Vector2i(((here + Vector2.ONE * within) / side).floor())
	var missing: Array[Vector2i] = []
	for column in range(first.x, last.x + 1):
		for row in range(first.y, last.y + 1):
			var corner := Vector2i(column, row) * side
			if corner not in squares and _from_square(corner, side, here) <= within and belongs.call(Vector2(corner)):
				missing.append(corner)
	missing.sort_custom(func(one: Vector2i, other: Vector2i) -> bool: return _from_square(one, side, here) < _from_square(other, side, here))
	var corners: PackedVector2Array = []
	for corner in missing:
		corners.append(corner)
	return corners


## A square of ground where it belongs, without anything on it.
func _ground(made: Dictionary, uvs: PackedVector2Array, indices: PackedInt32Array, material: Material) -> MeshInstance3D:
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = made.vertices
	arrays[Mesh.ARRAY_NORMAL] = made.normals
	arrays[Mesh.ARRAY_TEX_UV] = uvs
	arrays[Mesh.ARRAY_INDEX] = indices
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	mesh.surface_set_material(0, material)
	var ground := MeshInstance3D.new()
	ground.mesh = mesh
	ground.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	ground.position = _drawn(made.corner)
	return ground


func _add_far(made: Dictionary) -> void:
	var pixels := IsthmusWalk.far_pixels()
	var picture := Image.create_from_data(pixels, pixels, false, Image.FORMAT_RGB8, made.picture)
	var far := _ground(made, _far_uvs, _far_indices, far_material(made.corner, picture, _drifts))
	_far[made.corner] = far
	add_child(far)


## The pieces are there without a gap up to `x`, in metres from the player, and there are none beyond `y`.
static func pieces_end() -> Vector2:
	var corner_away := IsthmusWalk.side() / sqrt(2.0) + LOOKS_AFTER
	return Vector2(LOADS_WITHIN - corner_away, KEEPS_WITHIN + corner_away)


## For a square with this south-western corner on the map.
static func far_material(corner: Vector2i, picture: Image, drifts: Texture2D) -> ShaderMaterial:
	# Without smaller copies, it would flicker in the distance.
	picture.generate_mipmaps()
	var material := ShaderMaterial.new()
	material.shader = preload("res://far_ground.gdshader")
	material.set_shader_parameter("ground", ImageTexture.create_from_image(picture))
	material.set_shader_parameter("drifts", drifts)
	material.set_shader_parameter("sinks_within", pieces_end().x)
	material.set_shader_parameter("rises_beyond", pieces_end().y)
	material.set_shader_parameter("sinks_by", FAR_SINKS_BY)
	var region := IsthmusWalk.region_around(Vector2(corner) + Vector2.ONE * IsthmusWalk.far_side() / 2.0)
	material.set_shader_parameter("map_begins", region.position - Vector2(corner))
	material.set_shader_parameter("map_ends", region.end - Vector2(corner))
	return material


## The pieces so close to a place on the map, and where their north-western corners are drawn, as x and z.
func pieces_near(here: Vector2, within: float) -> Dictionary[MeshInstance3D, Vector2]:
	var near: Dictionary[MeshInstance3D, Vector2] = {}
	for corner in _pieces:
		if _from_square(corner, IsthmusWalk.side(), here) < within + IsthmusWalk.side():
			var at := _pieces[corner].position
			near[_pieces[corner]] = Vector2(at.x, at.z + IsthmusWalk.side())
	return near


func _add_piece(made: Dictionary) -> void:
	var corner: Vector2i = made.corner
	var piece := _ground(made, _uvs, _indices, LandMesh.material(made.picture))
	for index in _tree_models.size():
		piece.add_child(_trees(index, made.pines if index >= 2 else made.spruces))
	var from := _walk.measured_from()
	_houses[corner] = []
	for house in _walk.houses(corner, IsthmusWalk.side()):
		var at := Vector2(from.x - house.x, from.y + house.z)
		var one := _standing(_house_at(at), Transform3D(Basis.IDENTITY, house - piece.position))
		one.set_meta("at", at)
		_houses[corner].append(one)
		piece.add_child(one)
	for bunker in _walk.bunkers(corner, IsthmusWalk.side()):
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
		_plan_a_trench(trench)
	_first_field = _works.size()
	var fields := IsthmusWalk.fields()
	var turns := IsthmusWalk.field_turns()
	var widths := IsthmusWalk.field_widths()
	for index in fields.size():
		_works_at.append(fields[index])
		_works.append(_build_wire.bind(fields[index], turns[index], widths[index]))
	_first_dug = _works.size()


## From corner to corner on the map.
func _plan_a_trench(trench: PackedVector2Array) -> void:
	var from := trench[0]
	var middles := WorksMesh.steps(Transform2D(0.0, -from) * trench)
	for first in range(0, middles.size() - 1, WorksMesh.STEPS_IN_A_PIECE):
		_works_at.append(from + middles[mini(first + WorksMesh.STEPS_IN_A_PIECE / 2, middles.size() - 1)])
		_works.append(func() -> Node3D:
			var piece := MeshInstance3D.new()
			piece.mesh = WorksMesh.build_piece(middles, first, _height_from(from))
			piece.position = _drawn(from)
			return piece)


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
		if index < _first_field or index >= _first_dug or not _is_drawn_by_others(_works_at[index]):
			_to_build.append(index)
	_to_build.sort_custom(func(one: int, other: int) -> bool: return _works_at[one].distance_to(here) > _works_at[other].distance_to(here))
