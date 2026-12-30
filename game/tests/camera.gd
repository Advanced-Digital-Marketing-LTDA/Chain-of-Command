extends "res://tests/playtest.gd"
## Checks over frames of any length that the camera and the drawing go by the time that passes and not by
## the number of frames. It prints the number that everything is drawn from, to run it again.

const USUAL_FRAMES: Array[float] = [0.0, 1.0 / 120.0, 1.0 / 60.0, 1.0 / 30.0, 0.016, 0.05, 0.25, 0.5]
const TRIES := 40
## In metres, and in degrees for how wide the view is.
const CLOSE := 0.05
const KINDS: Array[String] = ["finn", "soviet", "runner", "leader"]
const DRAWN_WITHIN := 600.0


func _init() -> void:
	randomize()
	war_seed = OS.get_environment("CAMERA_SEED").to_int() if OS.has_environment("CAMERA_SEED") else randi()


func play() -> void:
	print("Drawn from CAMERA_SEED=", war_seed)
	game.set_process(false)
	game.start_war("platoon_leader", true)
	_check_the_following_camera()
	_check_the_camera_that_stays()
	_check_that_looking_changes_nothing()
	_check_the_pause()
	_check_the_bridge()
	_check_a_change_of_seat()
	game.start_war("squad_leader", true)
	_check_first_person()
	_check_that_looking_changes_nothing()
	_check_the_pause()
	_check_the_bridge()


func _anywhere_near(metres: float) -> Vector2:
	return Vector2(randf_range(-metres, metres), randf_range(-metres, metres))


func _a_frame() -> float:
	return USUAL_FRAMES.pick_random() if randf() < 0.5 else randf_range(0.0, 0.5)


## Frames of any length that add up to this many seconds.
func _frames_for(seconds: float) -> Array[float]:
	var all: Array[float] = []
	var left := seconds
	while left > 0.0:
		var frame := minf(_a_frame(), left)
		all.append(frame)
		left -= frame
	return all


func _show(all: Array[float]) -> void:
	for frame in all:
		game._show_war(frame)


func _check_the_following_camera() -> void:
	game.war.set_paused(false)
	var held := true
	var closes_in := true
	for _try in TRIES:
		var from := _anywhere_near(40.0)
		var seconds := randf_range(0.0, 1.0)
		game._follows = true
		game._ahead = from
		_show(_frames_for(seconds))
		var first: Vector3 = game._camera.position
		game._ahead = from
		_show(_frames_for(seconds))
		held = held and first.distance_to(game._camera.position) <= CLOSE
		var away: float = game._ahead.distance_to(game._ahead_of_the_player())
		closes_in = closes_in and away <= from.distance_to(game._ahead_of_the_player()) + CLOSE
	check(held, "the camera that follows is at the same place after the same time")
	check(closes_in, "and never further from where it wants to be")


func _check_the_camera_that_stays() -> void:
	var held := true
	for _try in TRIES:
		game._look_around(_anywhere_near(100.0))
		game._show_war(0.0)
		var at: Vector3 = game._camera.position
		_show(_frames_for(randf_range(0.0, 1.0)))
		held = held and at.distance_to(game._camera.position) <= CLOSE
	check(held, "a camera that has been moved away stays where it is")
	game._follows = true


func _check_first_person() -> void:
	game.war.set_paused(false)
	var held := true
	for _try in TRIES:
		var eyes := randf_range(0.0, 3.0)
		var wide := randf_range(10.0, 90.0)
		var seconds := randf_range(0.0, 1.0)
		game.war.crouch(randf() < 0.5)
		var shown: Array = []
		for _way in 2:
			game._eyes._eyes = eyes
			game._eyes.fov = wide
			_show(_frames_for(seconds))
			shown.append([game._eyes.position, game._eyes.fov])
		held = held and shown[0][0].distance_to(shown[1][0]) <= CLOSE and absf(shown[0][1] - shown[1][1]) <= CLOSE
	check(held, "the eyes are at the same place after the same time")


## Moving only the camera never moves anyone.
func _check_that_looking_changes_nothing() -> void:
	var war: WarSession = game.war
	var before := war.save()
	for _try in TRIES:
		if war.post() == "platoon_leader":
			game._look_around(_anywhere_near(500.0))
			game._zoom(randf_range(0.5, 2.0))
			game._follows = randf() < 0.5
		else:
			game._eyes.turn(_anywhere_near(2000.0))
			game._eyes.through_binoculars = randf() < 0.5
		game._show_war(_a_frame())
	check(war.save() == before, "looking around moves nobody")
	game._follows = true
	game._eyes.through_binoculars = false


func _check_the_pause() -> void:
	var war: WarSession = game.war
	war.set_paused(true)
	game._follows = true
	game._ahead = _anywhere_near(40.0)
	game._show_war(0.0)
	var seconds := war.seconds()
	var drawn := _everyone_drawn(war.player_spot(), 0.0, DRAWN_WITHIN)
	var camera: Vector3 = game._camera.position
	var held := true
	for _try in TRIES:
		var frame := _a_frame()
		war.advance(frame)
		game._show_war(frame)
		held = held and war.seconds() == seconds and drawn == _everyone_drawn(war.player_spot(), 0.0, DRAWN_WITHIN)
		if war.post() == "platoon_leader":
			held = held and camera.distance_to(game._camera.position) <= CLOSE
	check(held, "nothing moves while the game is paused, not even the camera")


## Plays frames of any length at normal speed while the player runs one way.
func _check_the_bridge() -> void:
	var war: WarSession = game.war
	war.set_speed(1)
	war.set_paused(false)
	var way := Vector2.from_angle(randf_range(0.0, TAU))
	war.walk(way)
	war.advance(0.25)
	var in_time := true
	var never_back := true
	var once := true
	for _try in TRIES * 3:
		var frame := _a_frame()
		var seconds := war.seconds()
		var spot := war.player_spot()
		war.advance(frame)
		# The War never jumps further than a quarter of a second, however long a frame takes.
		in_time = in_time and absf(war.seconds() - seconds - minf(frame, 0.25)) < 0.001
		never_back = never_back and (war.player_spot() - spot).dot(way) > -0.001
		var here := war.player_spot()
		var border := randf_range(0.0, DRAWN_WITHIN)
		var parts := _everyone_drawn(here, 0.0, border) + _everyone_drawn(here, border, DRAWN_WITHIN)
		parts.sort()
		once = once and parts == _everyone_drawn(here, 0.0, DRAWN_WITHIN)
	war.walk(Vector2.ZERO)
	check(in_time, "each frame plays its own time, and a quarter of a second at most")
	check(never_back, "nobody is drawn going backwards")
	check(once, "everyone is drawn in one band of distances and no other")


## Everyone who is drawn from so far up to so far, as sorted rows.
func _everyone_drawn(around: Vector2, from: float, to: float) -> Array[String]:
	var rows: Array[String] = []
	for kind in KINDS:
		var numbers: PackedFloat32Array = game.war.people(kind, around, from, to)
		for row in numbers.size() / Men.ROW:
			rows.append(kind + str(numbers.slice(row * Men.ROW, (row + 1) * Men.ROW)))
	rows.sort()
	return rows


func _check_a_change_of_seat() -> void:
	var held := true
	for _try in 4:
		game._ahead = _anywhere_near(40.0)
		game.take_post("general")
		game._ahead = _anywhere_near(40.0)
		game.take_post("platoon_leader")
		held = held and game._ahead.distance_to(game._ahead_of_the_player()) <= CLOSE
	check(held, "after a change of seat the camera starts where it wants to be")
