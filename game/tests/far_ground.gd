extends "res://tests/playtest.gd"
## Looks straight down on the ground far away and on a flat red one where the pieces close by would lie, to see
## which of them shows at every distance from the eye. It prints the number that everything is drawn from.

const TRIES := 10
const PIXELS := 200
## How much of the ground is seen across, in metres.
const ACROSS := 2400.0
const RED := Color(1.0, 0.0, 0.0)

var _world := SubViewport.new()
var _eye := Camera3D.new()
var _far := MeshInstance3D.new()
var _picture := Image.create(1, 1, false, Image.FORMAT_RGB8)
var _drifts := NoiseShapes.texture(64, 7.0, true)


func play() -> void:
	seed(OS.get_environment("FAR_SEED").to_int() if OS.has_environment("FAR_SEED") else _pick_a_seed())
	_build()
	for _try in TRIES:
		_eye.position = Vector3(randf_range(-5000.0, 5000.0), 100.0, randf_range(-5000.0, 5000.0))
		# As high above the ground close by as trees are, or lower.
		_far.position.y = randf_range(1.0, 11.0)
		var place := _pick_a_place()
		# The middle of the ground is the south-western corner of its square.
		var corner := Vector2i(place + Vector2(_eye.position.x, -_eye.position.z))
		_far.material_override = IsthmusGround.far_material(corner, _picture, _drifts)
		_world.render_target_update_mode = SubViewport.UPDATE_ONCE
		await frames(3)
		_check_what_shows(_world.get_texture().get_image(), place)
	_world.free()


## Where the eye is on the map: anywhere, or near its edge.
func _pick_a_place() -> Vector2:
	var bounds := IsthmusWalk.bounds()
	var region := IsthmusWalk.region_around(Vector2(randf_range(bounds.position.x, bounds.end.x), randf_range(bounds.position.y, bounds.end.y)))
	var place := region.position + Vector2(randf() * region.size.x, randf() * region.size.y)
	if randf() < 0.7:
		var from_the_edge := randf_range(0.0, ACROSS / 3.0)
		var axis := randi() % 2
		place[axis] = region.position[axis] + from_the_edge if randf() < 0.5 else region.end[axis] - from_the_edge
	return place


func _pick_a_seed() -> int:
	randomize()
	var picked := randi()
	print("Drawn from FAR_SEED=", picked)
	return picked


func _build() -> void:
	_world.own_world_3d = true
	_world.size = Vector2i.ONE * PIXELS
	root.add_child(_world)
	_eye.projection = Camera3D.PROJECTION_ORTHOGONAL
	_eye.size = ACROSS
	_eye.far = 300.0
	_eye.rotation_degrees.x = -90.0
	_world.add_child(_eye)
	# Both are larger than what is seen from anywhere.
	var near := MeshInstance3D.new()
	near.mesh = _plane(0)
	var red := StandardMaterial3D.new()
	red.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	red.albedo_color = RED
	near.material_override = red
	_world.add_child(near)
	_far.mesh = _plane(int(ACROSS * 6.0) / IsthmusWalk.far_apart())
	_picture.fill(Color(0.0, 1.0, 0.0))
	_world.add_child(_far)


func _plane(cuts: int) -> PlaneMesh:
	var plane := PlaneMesh.new()
	plane.size = Vector2.ONE * ACROSS * 6.0
	plane.subdivide_width = cuts
	plane.subdivide_depth = cuts
	return plane


func _check_what_shows(picture: Image, place: Vector2) -> void:
	# Heights in between are this close to one that has sunk and one that hasn't.
	var between := IsthmusWalk.far_apart() * sqrt(2.0) + 1.0
	var map := IsthmusWalk.region_around(place)
	var ends := IsthmusGround.pieces_end()
	var pixel := ACROSS / PIXELS
	var hides := true
	var shows := true
	var goes_on := true
	for column in PIXELS:
		for row in PIXELS:
			var aside := (Vector2(column, row) + Vector2.ONE * 0.5 - Vector2.ONE * PIXELS / 2.0) * pixel
			var away := aside.length()
			var there := place + Vector2(-aside.x, aside.y)
			var is_near := picture.get_pixel(column, row).r > 0.5
			if not map.grow(between).has_point(there):
				goes_on = goes_on and not is_near
			elif not map.grow(-between).has_point(there):
				continue
			elif away <= ends.x:
				hides = hides and is_near
			elif away >= ends.y + between:
				shows = shows and not is_near
	check(hides, "where the pieces are, the ground far away is hidden below them")
	check(shows, "and beyond the last of them it lies where it belongs")
	check(goes_on, "and so it does beyond the edge of the map, where there are none")
