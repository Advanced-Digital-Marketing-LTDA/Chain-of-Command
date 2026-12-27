extends SceneTree
## Plays the real game with key presses. Prints PASSED at the end only if every check held.

const SAVE := "user://test-war.json"

var _game: Node3D
var _failed := false


func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
	DirAccess.remove_absolute(SAVE)
	_game = (load("res://main.tscn") as PackedScene).instantiate()
	_game.save_path = SAVE
	_game.war = WarSession.start(7)
	root.add_child(_game)
	var war: WarSession = _game.war

	await _press(KEY_F9)
	_check(_message() == "There is no saved war yet.", "loading without a save says so")

	await _press(KEY_SPACE)
	var paused_at := war.unix_time()
	await _frames(70)
	_check(war.is_paused() and war.unix_time() == paused_at, "space stops time")

	await _press(KEY_4)
	_check(war.speed() == 240 and not war.is_paused(), "4 plays at the fastest speed")
	await _until_slowed(war)
	_check(war.speed() == 1 and _message() == _game.SHELLING_MESSAGE, "shelling slows time and tells the player")
	_check(_craters() > 0, "shells leave craters")

	await _press(KEY_SPACE)
	await _press(KEY_F5)
	var saved := war.save()
	_check(_message() == "War saved.", "F5 saves")

	await _press(KEY_3)
	await _frames(60)
	_check(war.save() != saved, "the war carries on after a save")
	await _press(KEY_F9)
	_check(war.save() == saved and war.is_paused(), "F9 brings back the saved war, paused")

	var file := FileAccess.open(SAVE, FileAccess.WRITE)
	file.store_string(saved.left(100))
	file.close()
	await _press(KEY_F9)
	_check(_message().begins_with("The saved war can't be opened."), "a damaged save says so")
	_check(war.save() == saved, "a damaged save leaves the war alone")

	DirAccess.remove_absolute(SAVE)
	if not _failed:
		print("PASSED")
	quit(1 if _failed else 0)


func _press(key: Key) -> void:
	var event := InputEventKey.new()
	event.keycode = key
	event.pressed = true
	root.push_input(event)
	await _frames(2)


func _frames(count: int) -> void:
	for _frame in count:
		await process_frame


func _until_slowed(war: WarSession) -> void:
	for _frame in 600:
		if war.speed() == 1:
			return
		await process_frame


func _message() -> String:
	return (_game.get_node("Hud").get_node("%Message") as Label).text


func _craters() -> int:
	return (_game.get_node("Battlefield/Craters") as MultiMeshInstance3D).multimesh.instance_count


func _check(held: bool, what: String) -> void:
	print("ok: " if held else "FAILED: ", what)
	_failed = _failed or not held
