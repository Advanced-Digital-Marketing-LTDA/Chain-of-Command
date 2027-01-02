extends SceneTree
## Plays the real game with key presses and clicks. Prints PASSED at the end only if every check
## held.

## The same War every time.
var war_seed := 7
var game: Node3D
var _failed := false
var _number := RegEx.create_from_string("\\d+(\\.\\d+)?")


func _initialize() -> void:
	_run.call_deferred()


## The checks. Each test fills this in.
func play() -> void:
	pass


## The battle for Summa in this Post. Its ground is small, and every Post has something to do there.
func begin_in_summa(post: String) -> void:
	game.start_war(post, false)
	await frames(2)


func press_key(key: Key) -> void:
	var event := InputEventKey.new()
	event.keycode = key
	event.physical_keycode = key
	event.pressed = true
	Input.parse_input_event(event)
	await frames(2)


func release_key(key: Key) -> void:
	var event := InputEventKey.new()
	event.keycode = key
	event.physical_keycode = key
	Input.parse_input_event(event)
	await frames(2)


## Presses the visible button that reads this. Fails if there is none, or it can't be pressed.
func press_button(text: String) -> void:
	for button: Button in root.find_children("*", "Button", true, false):
		if button.text == text and button.is_visible_in_tree() and not button.disabled:
			button.pressed.emit()
			await frames(2)
			return
	check(false, "there is a button for " + text)


func press_in_the_menu(text: String) -> void:
	await press_button("Menu")
	await press_button(text)


## Whether there is a visible button that reads this.
func offers(text: String) -> bool:
	for button: Button in root.find_children("*", "Button", true, false):
		if button.text == text and button.is_visible_in_tree():
			return true
	return false


## Whether the whole button that reads this can be seen and clicked.
func is_on_screen(text: String) -> bool:
	for button: Button in root.find_children("*", "Button", true, false):
		if button.text == text and button.is_visible_in_tree():
			return root.get_visible_rect().encloses(button.get_global_rect())
	return false


## Whether the player can read this. It takes what the game itself names and tells, not words of the test,
## so that a check doesn't depend on how something is worded.
func reads(text: String) -> bool:
	for label: Label in root.find_children("*", "Label", true, false):
		if label.is_visible_in_tree() and text in label.text:
			return true
	return false


## Whether the player can read these numbers, one after another and in whatever words, in this part of the
## screen.
func shows(numbers: Array, inside: Node) -> bool:
	var wanted := numbers.map(func(number: Variant) -> String: return str(number))
	var parts := inside.find_children("*", "Label", true, false)
	if inside is Label or inside is Button:
		parts.append(inside)
	for part: Control in parts:
		if part.is_visible_in_tree():
			var told := _number.search_all(part.text).map(func(found: RegExMatch) -> String: return found.get_string())
			for first in told.size() - wanted.size() + 1:
				if told.slice(first, first + wanted.size()) == wanted:
					return true
	return false


func frames(count: int) -> void:
	for _frame in count:
		await process_frame


## Plays at the fastest speed until this holds, for at most 11 days of the War, because bad weather can keep
## everyone on the ground for several. A slower speed doesn't miss what is over in a minute.
func fast_forward_until(done: Callable, speed := WarSession.speeds()[-1]) -> void:
	for _frame in 120000:
		if done.call():
			return
		if game.war.speed() != speed or game.war.is_paused():
			game.play_at(speed)
		await process_frame
	check(false, "the wait is over in time")


## A general who doesn't decide about aircraft sees every flight on the map, and reads how many each of these
## corps has and what they do.
func check_the_sky(screen: CanvasLayer, tab: VBoxContainer, corps: Array, points: Array) -> void:
	var war: WarSession = game.war
	war.set_paused(true)
	screen._desk.show_tab(Desk.AIR)
	await frames(2)
	check(screen._flights.is_visible_in_tree() and screen._flights._flights == war.flights_in_the_air(), "every flight is on the map")
	var labels := tab.find_children("*", "Label", true, false).filter(func(label: Label) -> bool: return label.is_visible_in_tree())
	var told := "|".join(labels.map(func(label: Label) -> String: return label.text))
	for name: String in corps:
		var part := told.substr(told.find(name))
		for fleet: Dictionary in war.aircraft_of(name):
			var row := "|".join([AirOverview.KINDS[fleet.aircraft], fleet.left, fleet.in_the_air, fleet.planned, fleet.can_fly, fleet.lost])
			check(row in part, "the %s has its %s counted" % [name, fleet.aircraft])
			check(fleet.types.is_empty() or WarText.types(fleet.types) in part, "and named by type")
		for mission: Dictionary in war.air_missions().filter(func(one: Dictionary) -> bool: return one.corps == name):
			check(WarText.air_mission(mission, points) in part, "and the player reads what they do")
		for report: Dictionary in war.air_reports().filter(func(one: Dictionary) -> bool: return one.corps == name).slice(0, AirReports.NEWEST):
			check(WarText.air_report(report) in part, "and what came of it")
	for delivery: Dictionary in war.aircraft_from_abroad():
		check(WarText.delivery(delivery) in told, "the player reads which aircraft come from abroad")


## An enemy unit at this place, as `WarSession.enemy_units()` describes them.
func an_enemy_unit(size: String, at: Vector2i) -> Dictionary:
	return {
		"size": size, "at": at, "reach": randi_range(250, 6000), "men": randi_range(1, 9000), "tanks": randi_range(0, 90),
		"off_by": randi_range(10, 60), "seen_at": game.war.unix_time() - randi_range(0, 3600), "lasts": 7200,
		"name": ["", "%dth Rifle Division" % randi_range(4, 200)].pick_random(), "under": ["", "%dth Rifle Corps" % randi_range(10, 60)].pick_random(),
		"parts": PackedStringArray(), "by_aircraft": true, "found_by": [],
	}


## Everything that is known of an enemy unit can be read at its sign, which a smaller one never hides. `show` puts
## these units on the map, and `place` says what is at a spot on it.
func check_enemy_signs(map: Control, show: Callable, place: Callable) -> void:
	var sizes: Array = MapSigns.ENEMY_UNITS.keys()
	var at := map.size / 2.0
	var holds := true
	for _try in 30:
		var middle := Vector2i(place.call(at))
		var pair := [randi() % sizes.size(), randi() % sizes.size()]
		pair.sort()
		var units: Array[Dictionary] = []
		for size: int in pair:
			units.append(an_enemy_unit(sizes[size], middle))
		var larger := units[1]
		if randi() % 2 == 0:
			units.reverse()
		show.call(units)
		var told: String = map._get_tooltip(at)
		var of_the_same_size: bool = pair[0] == pair[1]
		holds = holds and (told == WarText.enemy_unit(larger, map is SituationMap) or of_the_same_size and units.any(func(unit: Dictionary) -> bool: return told == WarText.enemy_unit(unit, map is SituationMap)))
		for known: String in [larger.name, larger.under, str(larger.men), WarText.clock(larger.seen_at)]:
			holds = holds and (of_the_same_size or known.is_empty() or known in told)
	var none: Array[Dictionary] = []
	show.call(none)
	check(holds and "Soviet" not in map._get_tooltip(at), "the player reads what is known of an enemy at its sign, and the largest comes on top")


func check(held: bool, what: String) -> void:
	print("ok: " if held else "FAILED: ", what)
	_failed = _failed or not held


func _run() -> void:
	game = (load("res://main.tscn") as PackedScene).instantiate()
	# The War goes the same way however fast the machine is.
	game.war_time_per_frame = INF
	# What the checks do to the War directly is on the screens in the next frame.
	game.screens_rest_for = 0.0
	root.add_child(game)
	# After the game is loaded, because the engine takes random numbers for that.
	seed(war_seed)
	await frames(2)
	await play()
	if not _failed:
		print("PASSED")
	quit(1 if _failed else 0)
