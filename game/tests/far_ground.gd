extends "res://tests/playtest.gd"
## Looks straight down on the ground far away and on a flat red one where the pieces close by would lie, to see
## which of them shows at every distance from the eye. It prints the number that everything is drawn from.

const TRIES := 6
const PIXELS := 200
## How much of the ground is seen across, in metres.
const ACROSS := 2400.0
const RED := Color(1.0, 0.0, 0.0)

var _world := SubViewport.new()
var _eye := Camera3D.new()
var _far := MeshInstance3D.new()


func play() -> void:
	seed(OS.get_environment("FAR_SEED").to_int() if OS.has_environment("FAR_SEED") else _pick_a_seed())
	_build()
	for _try in TRIES:
		_eye.position = Vector3(randf_range(-5000.0, 5000.0), 100.0, randf_range(-5000.0, 5000.0))
		# As high above the ground close by as trees are, or lower.
		_far.position.y = randf_range(1.0, 11.0)
		_world.render_target_update_mode = SubViewport.UPDATE_ONCE
		await frames(3)
		_check_what_shows(_world.get_texture().get_image())
	_world.free()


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
	var picture := Image.create(1, 1, false, Image.FORMAT_RGB8)
	picture.fill(Color(0.0, 1.0, 0.0))
	_far.material_override = IsthmusView.far_material(picture, NoiseShapes.texture(64, 7.0, true))
	_world.add_child(_far)


func _plane(cuts: int) -> PlaneMesh:
	var plane := PlaneMesh.new()
	plane.size = Vector2.ONE * ACROSS * 6.0
	plane.subdivide_width = cuts
	plane.subdivide_depth = cuts
	return plane


func _check_what_shows(picture: Image) -> void:
	var ends := IsthmusView.pieces_end()
	var pixel := ACROSS / PIXELS
	var hides := true
	var shows := true
	for column in PIXELS:
		for row in PIXELS:
			var away := (Vector2(column, row) + Vector2.ONE * 0.5 - Vector2.ONE * PIXELS / 2.0).length() * pixel
			var is_near := picture.get_pixel(column, row).r > 0.5
			if away <= ends.x:
				hides = hides and is_near
			elif away >= ends.y + IsthmusWalk.far_apart() * sqrt(2.0):
				shows = shows and not is_near
	check(hides, "where the pieces are, the ground far away is hidden below them")
	check(shows, "and beyond the last of them it lies where it belongs")
