extends SceneTree
## Plays the real game with key presses. Prints PASSED at the end only if every check held.

const SAVE := "user://test-war.json"
const LOG := "user://test-play-log.txt"
const HISTORY := "user://test-history.txt"

var _game: Node3D
var _failed := false


func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
	DirAccess.remove_absolute(SAVE)
	_game = (load("res://main.tscn") as PackedScene).instantiate()
	_game.save_path = SAVE
	_game.log_path = LOG
	_game.history_path = HISTORY
	_game.war_time_per_frame = INF
	_game.screens_rest_for = 0.0
	_game.war = WarSession.start(7, "platoon_leader", true)
	root.add_child(_game)
	var war: WarSession = _game.war
	war.answer("obey")

	_game.get_node("LeaderScreen").begin(war, null)

	var said := _message()
	await _press(KEY_F9)
	_check(_game.war == war and _message() != said, "loading without a save changes nothing, and says so")

	await _press(KEY_ENTER)
	var paused_at := war.unix_time()
	await _frames(70)
	_check(war.is_paused() and war.unix_time() == paused_at, "Enter stops time")

	for _press_count in 4:
		await _press(KEY_EQUAL)
	var speeds := WarSession.speeds()
	_check(war.speed() == speeds[-1] and not war.is_paused(), "= speeds time up to the fastest")
	await _press(KEY_MINUS)
	_check(war.speed() == speeds[-2], "- slows it down")
	await _press(KEY_EQUAL)
	await _until_slowed(war)
	_check(war.speed() == 1 and _message() == _game.ALERTS["shelling_began"], "shelling slows time and tells the player")
	_check(_craters() > 0, "shells leave craters")

	await _press(KEY_ENTER)
	said = _message()
	await _press(KEY_F5)
	var saved := war.save()
	_check(FileAccess.get_file_as_string(SAVE) == saved and _message() != said, "F5 saves, and says so")
	var history := FileAccess.get_file_as_string(HISTORY).strip_edges().split("\n")
	_check(history.size() == war.event_count(), "saving writes down every event")
	_check(history[-1].begins_with("#%d  " % (history.size() - 1)) and history[-1].count("#") > 1, "each with its causes")

	await _press(KEY_EQUAL)
	await _frames(60)
	_check(war.save() != saved, "the war carries on after a save")
	await _press(KEY_F5)
	var longer := FileAccess.get_file_as_string(HISTORY).strip_edges().split("\n")
	_check(longer.size() == war.event_count() and longer.slice(0, 5) == history.slice(0, 5), "the next save overwrites the same file")
	FileAccess.open(SAVE, FileAccess.WRITE).store_string(saved)
	await _press(KEY_F9)
	war = _game.war
	_check(war.save() == saved and war.is_paused(), "F9 brings back the saved war, paused")

	var file := FileAccess.open(SAVE, FileAccess.WRITE)
	file.store_string(saved.left(100))
	file.close()
	said = _message()
	await _press(KEY_F9)
	_check(_message() != said, "a damaged save says so")
	_check(_game.war == war and war.save() == saved, "a damaged save leaves the war alone")

	for _time in 3:
		push_error("made up by the test")
	_game._log.close()
	var written := FileAccess.get_file_as_string(LOG)
	for expected: String in ["Told: " + _game.ALERTS["shelling_began"], "Pressed Enter", "platoon_leader, %d×" % speeds[-1], "platoon_leader, paused", "player at ", "made up by the test", "The game was closed."]:
		_check(expected in written, "the play log has: " + expected)
	_check(written.count("made up by the test") == 2, "an error that keeps coming doesn't fill the log")

	DirAccess.remove_absolute(LOG)
	DirAccess.remove_absolute(HISTORY)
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
