extends "res://tests/playtest.gd"
## Checks each part of the walk over the Isthmus by itself, from places anywhere on it. It prints the number
## that everything is drawn from, to run it again.

const TRIES := 4
## For what needs no ground.
const MANY_TRIES := 60
const MAP_TRIES := 10
## In metres.
const CLOSE := 0.05
## A little more than what counts as reached.
const ARRIVES_WITHIN := 7.0
## No place is drawn from closer to the edge than this.
const FROM_THE_EDGE := 3000.0
const PATIENCE := 2000

var view: IsthmusView


func _init() -> void:
	randomize()
	war_seed = OS.get_environment("ISTHMUS_SEED").to_int() if OS.has_environment("ISTHMUS_SEED") else randi()


func play() -> void:
	print("Drawn from ISTHMUS_SEED=", war_seed)
	await _check_the_menu()
	_check_that_names_stay_on_the_map()
	for _try in TRIES:
		await _begin_at(_anywhere())
		await _check_the_keys()
		await _check_the_pause()
		await _check_the_ground()
		await _check_the_ground_far_away()
		_check_that_the_far_ground_sinks_deep_enough()
		_check_places_on_the_map()
		await _check_the_mouse_on_the_map()
		await _check_the_keys_on_the_map()
		await _check_the_pictures_of_the_map()
		await _check_a_new_destination()
		await _check_a_march()
		await _check_the_ground()
		await _check_the_ground_far_away()
		await _check_measuring_from_closer()
	_end()


func _anywhere() -> Vector2:
	var bounds := IsthmusWalk.bounds()
	var somewhere := Vector2(randf_range(bounds.position.x, bounds.end.x), randf_range(bounds.position.y, bounds.end.y))
	var region := IsthmusWalk.region_around(somewhere).grow(-FROM_THE_EDGE)
	return region.position + Vector2(randf() * region.size.x, randf() * region.size.y)


## So far from here, but on the same ground.
func _near(here: Vector2, away: Vector2) -> Vector2:
	var region := IsthmusWalk.region_around(here)
	return (here + away).clamp(region.position, region.end - Vector2.ONE)


func _away(least: float, most: float) -> Vector2:
	return Vector2.from_angle(randf_range(-PI, PI)) * randf_range(least, most)


func _begin_at(place: Vector2) -> void:
	_end()
	view = IsthmusView.new(game._daylight)
	view.walk = IsthmusWalk.start(place)
	view._heading = randf_range(-PI, PI)
	root.add_child(view)
	await frames(1)


func _end() -> void:
	if view != null:
		view.free()
		view = null


## The ground is prepared in real time, while a frame here takes almost none.
func _wait_until(done: Callable) -> bool:
	for _frame in PATIENCE:
		if done.call():
			return true
		OS.delay_msec(3)
		await process_frame
	return false


func _check_the_menu() -> void:
	var time := randi_range(0, Daylight.SECONDS_PER_DAY)
	game._daylight.show_time(time)
	var sight: float = game._daylight.sight()
	await press_button("Walk in Finland")
	var sees_far: bool = game._daylight.sight() > sight
	await press_button("Menu")
	check(offers("Load") and game._isthmus != null and not offers("Save") and not offers("Causes"), "a walk begins, and offers nothing that needs a war")
	await press_button("Menu")
	await _check_the_speed_buttons()
	await press_key(KEY_ESCAPE)
	await release_key(KEY_ESCAPE)
	check(game._isthmus == null and offers("Walk in Finland"), "Escape leads back to the choice of a Post")
	game._daylight.show_time(time)
	check(sees_far and game._daylight.sight() == sight, "men in a battle see as far as before, and less far than on the walk")


## In any order, each does to the walk what it says, and the player sees it.
func _check_the_speed_buttons() -> void:
	var speeds := Array(WarSession.speeds()).filter(func(it: int) -> bool: return it <= IsthmusView.FASTEST)
	var obeys := true
	for _try in MAP_TRIES:
		var speed: int = speeds.pick_random()
		await press_button("%d×" % speed)
		obeys = obeys and game._isthmus.speed == speed and not game._isthmus.is_paused and _pressed_speeds() == ["%d×" % speed]
		if randf() < 0.5:
			await press_button("Pause")
			obeys = obeys and game._isthmus.is_paused and _pressed_speeds().is_empty()
	check(obeys, "the buttons for speed and pause work on a walk, and show how fast time passes")


func _pressed_speeds() -> Array:
	var buttons: Array = game._hud._speeds.find_children("*", "Button", true, false).filter(func(button: Button) -> bool: return button.text.ends_with("×") and button.is_visible_in_tree() and button.button_pressed)
	return buttons.map(func(button: Button) -> String: return button.text)


## Someone else goes the same way without keys and has to come to the same place.
func _check_the_keys() -> void:
	view.set_process(false)
	var agrees := true
	for key: Key in IsthmusView.RUN_KEYS:
		view._heading = randf_range(-PI, PI)
		var ahead := Vector2(-sin(view._heading), -cos(view._heading))
		var goes: Vector2 = {KEY_W: ahead, KEY_S: -ahead, KEY_D: Vector2(-ahead.y, ahead.x), KEY_A: Vector2(ahead.y, -ahead.x)}[key]
		var seconds := randf_range(0.5, 20.0)
		# Both begin at exactly the same spot, or they could pass a tree on different sides.
		view.walk.stand_at(view.walk.place())
		var other := IsthmusWalk.start(view.walk.place())
		other.go(goes, seconds)
		await press_key(key)
		view._ski(seconds)
		await release_key(key)
		agrees = agrees and view.walk.place().distance_to(other.place()) < 0.1
	check(agrees, "each key moves the player to its side of where they look")
	view.set_process(true)
	var to := view.walk.place()
	await frames(5)
	check(view.walk.place() == to, "and they stop when it is let go")


func _check_the_pause() -> void:
	view.is_paused = true
	var from := view.walk.place()
	var key: Key = IsthmusView.RUN_KEYS.keys().pick_random()
	await press_key(key)
	await frames(randi_range(5, 40))
	check(view.walk.place() == from, "nobody moves while time stands still")
	await release_key(key)
	view.is_paused = false


func _check_the_ground() -> void:
	check(await _wait_until(_is_there_all_around), "the ground around the player comes")
	var is_near := func(corner: Vector2i) -> bool: return view._ground._from_square(corner, IsthmusWalk.side(), view.walk.place()) <= IsthmusGround.KEEPS_WITHIN + IsthmusGround.LOOKS_AFTER
	check(view._ground._pieces.keys().all(is_near), "and none is kept far away")


## Someone who looks along the ground, anywhere up to the end of the haze.
func _check_the_ground_far_away() -> void:
	check(await _wait_until(_is_there_up_to_the_haze), "there is ground wherever the haze doesn't hide it")
	var is_seen := func(corner: Vector2i) -> bool: return view.walk.place().distance_to(Vector2(corner) + Vector2.ONE * IsthmusWalk.far_side() / 2.0) <= view._daylight.haze().y + 2.5 * IsthmusWalk.far_side()
	check(view._ground._far.keys().all(is_seen), "and none is kept far beyond it")
	check(view._eyes.far >= view._daylight.haze().y, "and nothing is cut off before the haze ends")


func _is_there_up_to_the_haze() -> bool:
	var here := view.walk.place()
	var side := IsthmusWalk.far_side()
	var around := ceili(view._daylight.haze().y / side) + 1
	for column in range(-around, around + 1):
		for row in range(-around, around + 1):
			var corner := (Vector2i((here / side).floor()) + Vector2i(column, row)) * side
			var closest := here.clamp(Vector2(corner), Vector2(corner) + Vector2.ONE * side)
			if here.distance_to(closest) < view._daylight.haze().y and corner not in view._ground._far:
				return false
	return true


## Once the ground far away has sunk, all of it has to lie below the one close by.
func _check_that_the_far_ground_sinks_deep_enough() -> void:
	var is_deep := true
	for corner: Vector2i in view._ground._pieces:
		var piece := view._ground._pieces[corner]
		var middle := Vector2(corner) + Vector2.ONE * IsthmusWalk.side() / 2.0
		var far: MeshInstance3D = view._ground._far[Vector2i((middle / IsthmusWalk.far_side()).floor()) * IsthmusWalk.far_side()]
		is_deep = is_deep and _height_of(far, view._ground._drawn(middle)) - IsthmusGround.FAR_SINKS_BY < _height_of(piece, view._ground._drawn(middle))
	check(is_deep, "the ground far away sinks below the one close by")


## The mean height of the four corners around a spot on a square of ground.
func _height_of(square: MeshInstance3D, spot: Vector3) -> float:
	var vertices: PackedVector3Array = square.mesh.surface_get_arrays(0)[Mesh.ARRAY_VERTEX]
	var count := roundi(sqrt(vertices.size()))
	var apart := vertices[0].distance_to(Vector3(vertices[1].x, vertices[0].y, vertices[1].z))
	var column := clampi(floori((square.position.x - spot.x) / apart), 0, count - 2)
	var row := clampi(floori((spot.z - square.position.z) / apart), 0, count - 2)
	var here := row * count + column
	return (vertices[here].y + vertices[here + 1].y + vertices[here + count].y + vertices[here + count + 1].y) / 4.0


func _is_there_all_around() -> bool:
	var here := view.walk.place()
	var side := IsthmusWalk.side()
	var within := IsthmusGround.LOADS_WITHIN - IsthmusGround.LOOKS_AFTER
	var around := ceili(within / side) + 1
	for column in range(-around, around + 1):
		for row in range(-around, around + 1):
			var corner := (Vector2i((here / side).floor()) + Vector2i(column, row)) * side
			if view._ground._from_square(corner, side, here) <= within and corner not in view._ground._pieces:
				return false
	return true


func _shuffle_the_map() -> void:
	view._big.middle = _anywhere()
	view._big.metres = randf_range(IsthmusMap.CLOSEST, 100.0)


func _spot_on_the_map() -> Vector2:
	return Vector2(randf(), randf()) * view._big.size


func _check_places_on_the_map() -> void:
	var is_back := true
	var is_north_up := true
	for _try in MANY_TRIES:
		_shuffle_the_map()
		var at := _spot_on_the_map()
		var there := view._big.place(at)
		is_back = is_back and view._big.spot(there).distance_to(at) < 0.5
		var north := view._big.place(at + Vector2.UP * 10.0) - there
		var east := view._big.place(at + Vector2.RIGHT * 10.0) - there
		is_north_up = is_north_up and north.y > absf(north.x) and east.x > absf(east.y)
	check(is_back, "every spot on the map leads to a place and back")
	check(is_north_up, "with north at the top and east to the right")


func _check_that_names_stay_on_the_map() -> void:
	var picture := IsthmusPicture.new(null, 0)
	var stays := true
	for _try in MANY_TRIES:
		var room := Vector2(randf_range(200.0, 2000.0), randf_range(200.0, 1000.0))
		var box := picture._name_box(Vector2(randf(), randf()) * room, Vector2(randf_range(5.0, 190.0), randf_range(5.0, 30.0)), randf() < 0.5, room)
		stays = stays and Rect2(Vector2.ZERO, room).grow(CLOSE).encloses(box)
	check(stays, "no name leaves the map")


func _open_the_map() -> void:
	if not view._big.visible:
		await press_key(KEY_M)
		await release_key(KEY_M)
	check(view._big.visible, "M opens the big map")


func _check_the_mouse_on_the_map() -> void:
	await _open_the_map()
	_shuffle_the_map()
	view._big.middle = view.walk.place()
	var spot := _spot_on_the_map()
	var there := IsthmusWalk.inside(view._big.place(spot))
	var picked: Array[Vector2] = []
	view._big.picked.connect(func(at: Vector2) -> void: picked.append(at))
	for pressed: bool in [true, false]:
		var click := InputEventMouseButton.new()
		click.button_index = MOUSE_BUTTON_LEFT
		click.pressed = pressed
		click.position = spot
		view._big._gui_input(click)
	check(picked.size() == 1 and picked[0].distance_to(there) < CLOSE, "a click picks the place under it")
	check(not view._big.visible and view.walk.is_marching(), "and a march begins")
	view.walk.halt()


func _check_the_keys_on_the_map() -> void:
	await _open_the_map()
	view._big.middle = IsthmusWalk.bounds().get_center()
	view._big.metres = randf_range(IsthmusMap.CLOSEST, 50.0)
	var ways := {KEY_UP: Vector2(0.0, 1.0), KEY_DOWN: Vector2(0.0, -1.0), KEY_LEFT: Vector2(-1.0, 0.0), KEY_RIGHT: Vector2(1.0, 0.0)}
	var moves := true
	var key: Key = KEY_NONE
	for _press in randi_range(1, 6):
		key = ways.keys().pick_random()
		var was := view._big.middle
		await press_key(key)
		await release_key(key)
		moves = moves and (view._big.middle - was).normalized().dot(ways[key]) > 0.9
	check(moves, "the arrow keys move the big map")
	var aims_at := view._big.middle
	var picked: Array[Vector2] = []
	view._big.picked.connect(func(at: Vector2) -> void: picked.append(at))
	await press_key(KEY_ENTER)
	await release_key(KEY_ENTER)
	check(picked == [aims_at] and not view._big.visible, "and Enter picks the place in its middle")
	view.walk.halt()
	await _open_the_map()
	await press_key(KEY_ENTER)
	await release_key(KEY_ENTER)
	check(view._big.visible and not view.walk.is_marching(), "but nothing once the map is opened again, before an arrow key moves it")


## The workers can finish an older picture after a newer one.
func _check_the_pictures_of_the_map() -> void:
	await _open_the_map()
	var is_newest := func() -> bool: return view._big._picture.pictured.is_equal_approx(view._big._picture.asked)
	var comes := true
	var stays := true
	for _try in MAP_TRIES:
		for _ask in randi_range(2, 4):
			_shuffle_the_map()
			await frames(2)
			OS.delay_msec(randi_range(0, 10))
		comes = comes and await _wait_until(is_newest)
		for _frame in 20:
			OS.delay_msec(5)
			await process_frame
			stays = stays and is_newest.call()
		stays = stays and view._big._picture.pictured.grow(1.0).encloses(view._big._shown())
	check(comes, "the picture that was asked for last comes")
	check(stays, "and stays, and covers the map")
	await press_key(KEY_M)
	await release_key(KEY_M)


## The way to the first one can be found after the player has changed their mind, or before.
func _check_a_new_destination() -> void:
	var here := view.walk.place()
	view.walk.march(_near(here, _away(1000.0, 40000.0)))
	OS.delay_msec(randi_range(0, 30))
	var to := _near(here, _away(1000.0, 40000.0))
	view.walk.march(to)
	check(await _wait_until(func() -> bool: return not view.walk.way().is_empty()), "a way is found")
	var leads_there := true
	for _frame in 40:
		OS.delay_msec(5)
		await process_frame
		leads_there = leads_there and view.walk.way()[-1].distance_to(to) < ARRIVES_WITHIN
	check(leads_there, "and it leads to where the player wanted to go last")
	view.walk.halt()


func _check_a_march() -> void:
	var to := _near(view.walk.place(), _away(900.0, 1500.0))
	await _wait_until(_is_there_all_around)
	view.walk.march(to)
	view.go_at(IsthmusView.FASTEST)
	# A lambda changes a copy of a number, but not of an array.
	var without_ground: Array[Vector2] = []
	var shown_elsewhere: Array[Vector2] = []
	var arrives := await _wait_until(func() -> bool:
		var here := view.walk.place()
		if not _stands_on_ground():
			without_ground.append(here)
		if view._small.middle.distance_to(here) >= ARRIVES_WITHIN:
			shown_elsewhere.append(here)
		return not view.walk.is_marching())
	view.go_at(1)
	check(arrives and view.walk.place().distance_to(to) < ARRIVES_WITHIN, "a march arrives")
	check(without_ground.is_empty(), "with ground under the player all the way")
	check(shown_elsewhere.is_empty(), "and the small map shows where they are")


func _stands_on_ground() -> bool:
	var side := IsthmusWalk.side()
	return Vector2i((view.walk.place() / side).floor()) * side in view._ground._pieces


## Someone far from where everything is measured from goes on until it is measured from closer by.
func _check_measuring_from_closer() -> void:
	var outwards: Vector2 = [Vector2.UP, Vector2.DOWN, Vector2.LEFT, Vector2.RIGHT].pick_random()
	var corner := Vector2(randi_range(2, 25), randi_range(2, 15)) * 5000.0
	await _begin_at(corner + outwards * randf_range(2480.0, 2499.0) + Vector2(outwards.y, outwards.x) * randf_range(-2000.0, 2000.0))
	await _wait_until(_is_there_up_to_the_haze)
	await _wait_until(_is_there_all_around)
	var measured_from: Vector2i = view.walk.measured_from()
	var before := _where_pieces_are()
	var seconds := 0
	while view.walk.measured_from() == measured_from and seconds < 5000:
		view.walk.go(Vector2(-outwards.x, outwards.y), 1.0)
		view._measure_from_closer()
		seconds += 1
	check(view.walk.measured_from() != measured_from, "everything is measured from closer by after a while")
	var after := _where_pieces_are()
	check(not before.is_empty() and before.keys().all(func(square: MeshInstance3D) -> bool: return after[square].distance_to(before[square]) < CLOSE), "and stays where it is on the map")
	check(view.walk.at().length() < 5000.0, "and the player is drawn close to zero")


## Where all the ground is drawn, near and far, as places on the map.
func _where_pieces_are() -> Dictionary:
	var from: Vector2i = view.walk.measured_from()
	var places := {}
	for square: MeshInstance3D in view._ground._pieces.values() + view._ground._far.values():
		var at := square.position
		places[square] = Vector2(from.x - at.x, from.y + at.z)
	return places
