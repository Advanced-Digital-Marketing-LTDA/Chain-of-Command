extends "res://tests/playtest.gd"
## Walks over the Isthmus: the ground is there wherever the player goes, the maps show where they are, and
## everything stays where it is when it is measured from somewhere else.

const ACROSS := Vector2(6000.0, -4000.0)

var view: IsthmusView


func play() -> void:
	await press_button("Walk the Isthmus")
	view = game._isthmus
	check(view != null, "the walk begins")
	check(await _ground_comes(), "the ground around the player comes")
	check(_trees() > 0 or _houses() > 0, "something stands on it")

	var from := view.walk.place()
	await press_key(KEY_W)
	await frames(60)
	await release_key(KEY_W)
	var went := view.walk.place() - from
	check(went.length() > 0.5, "W moves the player")
	var looks := Vector2(sin(view._heading), -cos(view._heading))
	check(went.normalized().dot(looks) > 0.9, "to where they look")
	from = view.walk.place()
	await frames(20)
	check(view.walk.place() == from, "and they stop when it is let go")

	await press_key(KEY_SPACE)
	await press_key(KEY_W)
	await frames(20)
	check(view.walk.place() == from, "nobody moves while time stands still")
	await release_key(KEY_W)

	await press_key(KEY_M)
	check(view._big.visible, "M opens the big map")
	await _click_on_the_map(from + ACROSS)
	check(not view._big.visible and view.walk.is_marching(), "a click on it begins a march")
	await press_button("240×")
	var far_off := 0.0
	var shifts := 0
	for _frame in 6000:
		if not view.walk.is_marching():
			break
		var measured_from: Vector2i = view.walk.measured_from()
		var fixed := _where_pieces_are()
		await process_frame
		if view.walk.measured_from() != measured_from:
			shifts += 1
			var now := _where_pieces_are()
			for corner: Vector2i in fixed:
				if corner in now:
					far_off = maxf(far_off, now[corner].distance_to(fixed[corner]))
		if not _stands_on_ground():
			check(false, "there is ground under the player at %s" % view.walk.place())
			break
		# The ground is prepared in real time, while a frame of a test takes almost none.
		OS.delay_msec(2)
	check(view.walk.place().distance_to(from + ACROSS) < 20.0, "the player arrives where the click was")
	check(shifts > 0 and far_off < 0.01, "everything stays where it is on the map when it is measured from closer by")
	check(view.walk.at().length() < 6000.0, "the player is never drawn far from zero")
	check(view._small.middle.distance_to(view.walk.place()) < 1.0, "the small map shows where the player is")
	check(await _ground_comes(), "the ground there comes")
	check(view._pieces.keys().all(func(corner: Vector2i) -> bool: return view._from_piece(corner, view.walk.place()) <= IsthmusView.KEEPS_WITHIN + IsthmusView.LOOKS_AFTER), "and what is far away goes")

	for at: Vector2 in [Vector2.ZERO, Vector2(500.0, 300.0), view._big.size]:
		var there := view._big.place(at)
		check(view._big.spot(there).distance_to(at) < 0.1, "the big map finds the place under a click")

	await press_key(KEY_ESCAPE)
	check(game._isthmus == null and offers("Squad Leader"), "Escape leads back to the choice of a Post")
	await press_button("Platoon Leader")
	check(game.war != null and game.get_node("Battlefield").visible, "a war can begin after a walk")


## Waits until every piece near the player is there.
func _ground_comes() -> bool:
	for _try in 1000:
		await process_frame
		if _is_there_within(IsthmusView.LOADS_WITHIN - IsthmusView.LOOKS_AFTER):
			return true
		OS.delay_msec(5)
	return false


func _is_there_within(metres: float) -> bool:
	var here := view.walk.place()
	var side := IsthmusWalk.side()
	var around := ceili(metres / side) + 1
	for column in range(-around, around + 1):
		for row in range(-around, around + 1):
			var corner := (Vector2i((here / side).floor()) + Vector2i(column, row)) * side
			if view._from_piece(corner, here) <= metres and corner not in view._pieces:
				return false
	return true


func _stands_on_ground() -> bool:
	var side := IsthmusWalk.side()
	return Vector2i((view.walk.place() / side).floor()) * side in view._pieces


## Where the pieces are drawn, as places on the map.
func _where_pieces_are() -> Dictionary:
	var from: Vector2i = view.walk.measured_from()
	var places := {}
	for corner: Vector2i in view._pieces:
		var at := view._pieces[corner].position
		places[corner] = Vector2(from.x - at.x, from.y + at.z)
	return places


func _trees() -> int:
	var count := 0
	for trees: MultiMeshInstance3D in view._still.find_children("*", "MultiMeshInstance3D", true, false):
		count += trees.multimesh.instance_count
	return count


func _houses() -> int:
	return view._still.find_children("*", "MeshInstance3D", true, false).filter(func(it: MeshInstance3D) -> bool: return it.mesh == view._house).size()


func _click_on_the_map(place: Vector2) -> void:
	for pressed: bool in [true, false]:
		var click := InputEventMouseButton.new()
		click.button_index = MOUSE_BUTTON_LEFT
		click.pressed = pressed
		click.position = view._big.spot(place)
		view._big._gui_input(click)
	await frames(2)
