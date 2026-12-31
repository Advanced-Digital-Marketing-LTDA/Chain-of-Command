class_name IsthmusView
extends Node3D
## The whole Karelian Isthmus through the eyes of someone who skis over it. The ground around them is prepared
## in the background, and everything is drawn from a point nearby, which moves on with them.

signal left
## Something of the player's own is heard, by the names of `Sounds`.
signal sounded(sound: String)
signal told(message: String)

## Noon on the day that the attack on Summa began.
const TIME := -948024000
## How far the light turns, in degrees, so that the sun stands in the south at noon.
const SUN_TURNS := 111.3
## Where the player starts, on the map: on the road through Summa.
const STARTS_AT := Vector2(38300.0, 50900.0)
## How far one sees on a clear day, in metres.
const SEES := 10000.0
## Pieces of ground whose middles are this close are loaded, in metres, and go again beyond `KEEPS_WITHIN`.
const LOADS_WITHIN := 660.0
const KEEPS_WITHIN := 800.0
## Pieces that go into the picture in one frame.
const PIECES_A_FRAME := 2
## Farther away the ground has large squares without single trees. Below the pieces it lies this deep, in metres,
## which is more than its woods are high.
const FAR_SINKS_BY := 20.0
## The woods there have the color of their trees, and not of the snow below them.
const FAR_WOODS := Color(0.2, 0.24, 0.23)
## Trenches and barbed wire are built this close, and go again a little further off.
const WORKS_WITHIN := 600.0
const WORKS_KEPT_WITHIN := 700.0
## What has to come and go is looked at again after so many metres.
const LOOKS_AFTER := 10.0
## The colors of `LandMesh` and one for railways.
const RAILWAY := Color(0.36, 0.33, 0.31)
const EYES := 1.65
const STRAND := Color(0.12, 0.1, 0.1)
const STRANDS_ABOVE := 0.8
## Faster than this, the ground could not keep up.
const FASTEST := 240
## Seconds without the mouse until someone who marches looks where they go, and how fast they turn there.
const LOOKS_AHEAD_AFTER := 1.5
const TURNS_AHEAD := 2.5
const STEP := 0.98
const PANEL := 300.0
## Where the bar at the top of the screen ends.
const BELOW_THE_BAR := 60.0
const SMALL_MAP_SHOWS := 6000.0
const NAMED_WITHIN := 1500.0
const POINTS: Array[String] = ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"]
const RUN_KEYS: Dictionary[Key, Vector2] = {
	KEY_W: Vector2.UP,
	KEY_A: Vector2.LEFT,
	KEY_S: Vector2.DOWN,
	KEY_D: Vector2.RIGHT,
}
const KEYS := "WASD skis, M opens the map to march (click, or arrows and Enter), - and = change the speed, Space pauses, Esc leaves."

var walk := IsthmusWalk.start(STARTS_AT)
## Seconds that pass in a real one.
var speed := 1
var is_paused := false:
	set(paused):
		is_paused = paused
		_hold_the_mouse()

var _daylight: Daylight
var _eyes := Camera3D.new()
var _snow := FallingSnow.new()
## Everything that stands still, measured from the walk's own point.
var _still := Node3D.new()
var _drifts := NoiseShapes.texture(512, 7.0, true)
var _tree_models: Array[Mesh] = [Models.mesh("spruce"), Models.mesh("spruce_far"), Models.mesh("pine"), Models.mesh("pine_far")]
var _house := Models.mesh("house")
var _bunker := Models.mesh("bunker")
## They are the same for every piece.
var _uvs := LandMesh.uvs()
var _indices := LandMesh.indices()
var _colors := PackedColorArray(LandMesh.COLORS + [RAILWAY])
var _pieces: Dictionary[Vector2i, MeshInstance3D] = {}
var _far_uvs := LandMesh.uvs(IsthmusWalk.far_side() / IsthmusWalk.far_apart() + 1)
## For woods, open ground, swamp, ice and villages.
var _far_colors := PackedColorArray([FAR_WOODS] + LandMesh.COLORS.slice(1, 5))
var _far_indices := LandMesh.indices(IsthmusWalk.far_side() / IsthmusWalk.far_apart() + 1)
var _far: Dictionary[Vector2i, MeshInstance3D] = {}
## Trenches and barbed wire: where the middle of each is on the map, how to build it, and those that are built.
var _works_at: PackedVector2Array = []
var _works: Array[Callable] = []
var _built: Dictionary[int, Node3D] = {}
var _to_build: Array[int] = []
var _looked_at := Vector2.INF
var _heading := 0.0
var _pitch := 0.0
var _since_turned := 0.0
var _walked := 0.0
var _names := IsthmusWalk.names()
var _screen := CanvasLayer.new()
var _compass := Control.new()
var _where: Label
var _small: IsthmusMap
var _big: IsthmusMap


func _init(daylight: Daylight) -> void:
	_daylight = daylight


func _ready() -> void:
	for shown: Node3D in [_still, _snow, _eyes]:
		add_child(shown)
	_eyes.near = 0.05
	_eyes.fov = FirstPerson.SEES
	_eyes.make_current()
	_daylight.sees_by_day = SEES
	_daylight.show_haze(true)
	_daylight.show_time(TIME)
	_eyes.far = _daylight.haze().y
	_daylight.rotation_degrees.y = SUN_TURNS
	_daylight.cast_shadows_up_to(130.0)
	_plan_the_works()
	_build_the_screen()
	_hold_the_mouse()


func _exit_tree() -> void:
	_daylight.sees_by_day = Daylight.SEES_BY_DAY
	_daylight.rotation_degrees.y = 0.0
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE


func _process(delta: float) -> void:
	var was := walk.place()
	if not is_paused:
		_ski(delta * speed)
	_since_turned += delta
	var here := walk.place()
	_look_ahead(here - was, delta)
	_step_on(here.distance_to(was))
	_measure_from_closer()
	_load_around(here)
	var bob := sin(_walked * 3.2) * 0.02 if speed == 1 else 0.0
	_eyes.position = walk.at() + Vector3.UP * (EYES + bob)
	_eyes.rotation = Vector3(_pitch, _heading, 0.0)
	_snow.fall(_eyes.position, _daylight.on_everything(), is_paused)
	_compass.queue_redraw()
	_small.look_at(here, _heading)
	_big.look_at(here, _heading)
	_where.text = _tell_where(here)


func go_at(new_speed: int) -> void:
	if new_speed > FASTEST:
		told.emit("Here you ski up to %d times as fast." % FASTEST)
	speed = mini(new_speed, FASTEST)
	is_paused = false


## In first person the mouse belongs to the player's eyes, whatever is under it.
func _input(event: InputEvent) -> void:
	if Input.mouse_mode != Input.MOUSE_MODE_CAPTURED or not event is InputEventMouse:
		return
	get_viewport().set_input_as_handled()
	var moved := event as InputEventMouseMotion
	if moved:
		_since_turned = 0.0
		_heading = wrapf(_heading - moved.screen_relative.x * FirstPerson.TURNS, -PI, PI)
		_pitch = clampf(_pitch - moved.screen_relative.y * FirstPerson.TURNS, -FirstPerson.STEEPEST, FirstPerson.STEEPEST)


func _unhandled_input(event: InputEvent) -> void:
	if not event is InputEventKey or not event.is_pressed() or event.is_echo():
		return
	var speeds: Array = Array(WarSession.speeds()).filter(func(it: int) -> bool: return it <= FASTEST)
	match (event as InputEventKey).keycode:
		KEY_M:
			_show_the_big_map(not _big.visible)
		KEY_ESCAPE when _big.visible:
			_show_the_big_map(false)
		KEY_ESCAPE:
			left.emit()
		KEY_SPACE:
			is_paused = not is_paused
		KEY_EQUAL, KEY_KP_ADD:
			go_at(speeds[mini(speeds.find(speed) + 1, speeds.size() - 1)])
		KEY_MINUS, KEY_KP_SUBTRACT:
			go_at(speeds[maxi(speeds.find(speed) - 1, 0)])


func _hold_the_mouse() -> void:
	var holds := not is_paused and not _big.visible
	Input.mouse_mode = Input.MOUSE_MODE_CAPTURED if holds else Input.MOUSE_MODE_VISIBLE


func _show_the_big_map(shows: bool) -> void:
	_big.visible = shows
	_small.visible = not shows
	if shows:
		_big.begin_at(walk.place())
	_hold_the_mouse()


func _on_picked(at: Vector2) -> void:
	walk.march(at)
	is_paused = false
	_show_the_big_map(false)


func _ski(seconds: float) -> void:
	var run := Vector2.ZERO
	for key in RUN_KEYS:
		if Input.is_physical_key_pressed(key):
			run += RUN_KEYS[key]
	if run:
		walk.go(run.rotated(-_heading), seconds)
	else:
		walk.follow(seconds)


## Someone who marches and leaves the mouse alone looks where they go.
func _look_ahead(moved: Vector2, delta: float) -> void:
	if not walk.is_marching() or moved.is_zero_approx() or _since_turned < LOOKS_AHEAD_AFTER:
		return
	var goes := Vector2(-moved.x, moved.y)
	var turns := 1.0 - exp(-TURNS_AHEAD * delta)
	_heading = lerp_angle(_heading, atan2(-goes.x, -goes.y), turns)
	_pitch = lerpf(_pitch, 0.0, turns)


func _step_on(metres: float) -> void:
	var steps := floori(_walked / STEP)
	_walked += metres
	if speed == 1 and floori(_walked / STEP) > steps:
		sounded.emit("step")


## Numbers far from zero are too coarse to draw with, so everything is measured from somewhere near.
func _measure_from_closer() -> void:
	var by := walk.come_closer()
	if by == Vector3.ZERO:
		return
	for shown: Node3D in _still.get_children():
		shown.position += by
	_snow.restart()


## Where a place on the map is drawn, without its height.
func _drawn(at: Vector2) -> Vector3:
	var from := walk.measured_from()
	return Vector3(from.x - at.x, 0.0, at.y - from.y)


func _load_around(here: Vector2) -> void:
	if here.distance_to(_looked_at) >= LOOKS_AFTER:
		_looked_at = here
		_ask_for_ground(here)
		_plan_what_to_build(here)
	for _piece in PIECES_A_FRAME:
		var made := walk.next_piece()
		if made.is_empty():
			break
		if _from_square(made.corner, IsthmusWalk.side(), here) <= KEEPS_WITHIN:
			_add_piece(made)
	var far := walk.next_far()
	var far_side := IsthmusWalk.far_side()
	if not far.is_empty() and _from_square(far.corner, far_side, here) <= _far_within() + far_side:
		_add_far(far)
	if not _to_build.is_empty():
		var nearest: int = _to_build.pop_back()
		_built[nearest] = _works[nearest].call()
		_still.add_child(_built[nearest])


## How far off the middle of a square is.
func _from_square(corner: Vector2i, side: int, here: Vector2) -> float:
	return here.distance_to(Vector2(corner) + Vector2.ONE * side / 2.0)


func _ask_for_ground(here: Vector2) -> void:
	var side := IsthmusWalk.side()
	_leave_behind(_pieces, side, here, KEEPS_WITHIN)
	var is_on_the_map := func(corner: Vector2) -> bool: return Rect2i(Vector2i.ZERO, IsthmusWalk.size()).has_point(corner)
	walk.ask_for(_missing(_pieces, side, here, LOADS_WITHIN, is_on_the_map), _colors)
	var far_side := IsthmusWalk.far_side()
	_leave_behind(_far, far_side, here, _far_within() + far_side)
	walk.ask_for_far(_missing(_far, far_side, here, _far_within(), func(_corner: Vector2) -> bool: return true), _far_colors)


## The far ground whose middle is this close is loaded, so that the haze hides everything before it ends.
func _far_within() -> float:
	return _daylight.haze().y + IsthmusWalk.far_side() / sqrt(2.0) + LOOKS_AFTER


func _leave_behind(squares: Dictionary[Vector2i, MeshInstance3D], side: int, here: Vector2, kept_within: float) -> void:
	for corner: Vector2i in squares.keys():
		if _from_square(corner, side, here) > kept_within:
			squares[corner].queue_free()
			squares.erase(corner)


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
	_still.add_child(far)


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
	material.set_shader_parameter("map_begins", Vector2(-corner))
	material.set_shader_parameter("map_ends", Vector2(IsthmusWalk.size() - corner))
	return material


func _add_piece(made: Dictionary) -> void:
	var corner: Vector2i = made.corner
	var piece := _ground(made, _uvs, _indices, LandMesh.material(made.picture, _drifts))
	for index in _tree_models.size():
		piece.add_child(_trees(index, made.pines if index >= 2 else made.spruces))
	for house in walk.houses(corner, IsthmusWalk.side()):
		piece.add_child(_standing(_house, Transform3D(Basis.IDENTITY, house - piece.position)))
	for bunker in walk.bunkers(corner, IsthmusWalk.side()):
		piece.add_child(_standing(_bunker, Transform3D(bunker.basis, bunker.origin - piece.position)))
	_pieces[corner] = piece
	_still.add_child(piece)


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
	if model % 2 == 1:
		trees.visibility_range_begin = BattlefieldView.BRANCHES_WITHIN
	else:
		trees.visibility_range_end = BattlefieldView.BRANCHES_WITHIN
	return trees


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


func _plan_what_to_build(here: Vector2) -> void:
	for index in _built.keys():
		if _works_at[index].distance_to(here) > WORKS_KEPT_WITHIN:
			_built[index].queue_free()
			_built.erase(index)
	_to_build.clear()
	for index in _works_at.size():
		if _works_at[index].distance_to(here) <= WORKS_WITHIN and index not in _built:
			_to_build.append(index)
	_to_build.sort_custom(func(one: int, other: int) -> bool: return _works_at[one].distance_to(here) > _works_at[other].distance_to(here))


func _build_the_screen() -> void:
	_screen.layer = 0
	add_child(_screen)
	_compass.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_screen.add_child(_compass)
	_compass.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_compass.draw.connect(func() -> void: EyeLevel.draw_compass(_compass, _heading))
	_small = IsthmusMap.new(walk, 0, _names)
	_small.metres = SMALL_MAP_SHOWS / PANEL
	_small.custom_minimum_size = Vector2.ONE * PANEL
	Ui.panel(_screen, Control.PRESET_BOTTOM_RIGHT).add_child(_small)
	var stack := Ui.panel(_screen, Control.PRESET_BOTTOM_LEFT)
	_where = Ui.label("", &"TitleLabel")
	stack.add_child(_where)
	stack.add_child(Ui.label(KEYS))
	_big = IsthmusMap.new(walk, 1, _names)
	_big.can_be_moved = true
	_big.picked.connect(_on_picked)
	_big.hide()
	_screen.add_child(_big)
	_big.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_big.offset_top = BELOW_THE_BAR


## The nearest place with a name, and how far off it is.
func _tell_where(here: Vector2) -> String:
	var nearest: Dictionary = {}
	var away := INF
	for named: Dictionary in _names:
		var far := here.distance_to(named.at)
		if named.kind == "place" and far < away:
			away = far
			nearest = named
	if away < NAMED_WITHIN:
		return nearest.name
	var from_there: Vector2 = here - nearest.at
	var bearing := fposmod(atan2(from_there.x, from_there.y), TAU)
	return "%.0f km %s of %s" % [away / 1000.0, POINTS[roundi(bearing / TAU * 8.0) % 8], nearest.name]
