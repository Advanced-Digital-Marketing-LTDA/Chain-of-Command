extends "res://tests/playtest.gd"
## Checks that the game works only as hard as it has to: the screens rest between what happens, the War waits while
## another window is in front, and the graphics fit the card. It prints the number that everything is drawn from, to
## run it again.

const TRIES := 60
const NOT_YET := "not yet"


func _init() -> void:
	randomize()
	war_seed = OS.get_environment("RESTING_SEED").to_int() if OS.has_environment("RESTING_SEED") else randi()


func play() -> void:
	print("Drawn from RESTING_SEED=", war_seed)
	_check_the_graphics()
	await _check_the_frame_rate("before a war")
	for post: String in ["general", "platoon_leader", "soldier"]:
		await begin_in_summa(post)
		await _check_the_frame_rate("as " + post)
		await _check_the_background()
		game.set_process(false)
		_check_that_the_screens_rest()
		game.set_process(true)


## The level is the finest one that is fast enough, and a faster card never gets a simpler one.
func _check_the_graphics() -> void:
	var fits := true
	var is_fair := true
	for _try in TRIES:
		var takes: Array[float] = []
		for _level in Graphics.LEVELS.size():
			takes.append(randf_range(0.0, 2.0 * Graphics.MAY_TAKE))
		if randf() < 0.2:
			takes[randi() % takes.size()] = Graphics.MAY_TAKE
		var level := Graphics.fastest_enough(takes)
		var finer := takes.slice(0, level)
		fits = fits and finer.all(func(time: float) -> bool: return time > Graphics.MAY_TAKE)
		fits = fits and (takes[level] <= Graphics.MAY_TAKE or level == takes.size() - 1)
		var faster: Array[float] = []
		faster.assign(takes.map(func(time: float) -> float: return time * randf()))
		is_fair = is_fair and Graphics.fastest_enough(faster) <= level
	check(fits, "the finest level that is fast enough is picked")
	check(is_fair, "a faster card never gets a simpler level")


func _check_the_frame_rate(when: String) -> void:
	var label: Label = game._hud._frame_rate
	label.text = NOT_YET
	# It is told once a second of real time, which takes as many frames as the computer can do.
	var began := Time.get_ticks_msec()
	while label.text == NOT_YET and Time.get_ticks_msec() - began < 5000:
		await process_frame
	check(label.is_visible_in_tree() and shows([game._hud._frame_rates.back()], label), "the frame rate can be read %s" % when)


## Whether the War went on or was paused, it is the same again once the player is back.
func _check_the_background() -> void:
	for _time in 2:
		# An Order that waits for an answer stops the War anyway.
		game.toggle_pause()
		var is_paused: bool = game.war.is_paused()
		game.notification(Node.NOTIFICATION_APPLICATION_FOCUS_OUT)
		var left_at: String = game.war.save()
		await frames(randi_range(2, 20))
		check(game.war.is_paused() and game.war.save() == left_at, "the war waits while another window is in front")
		game.notification(Node.NOTIFICATION_APPLICATION_FOCUS_IN)
		check(game.war.is_paused() == is_paused, "and then goes on as before")
	game.war.set_paused(true)


## Over frames of any length, the screens are brought up to date as soon as they have rested long enough, or when the
## player does something, and never in between.
func _check_that_the_screens_rest() -> void:
	game.screens_rest_for = randf_range(0.02, 0.5)
	game._show_war(game.screens_rest_for)
	var rested := 0.0
	var holds := true
	for _try in TRIES:
		var delta := randf_range(0.0, 0.6 * game.screens_rest_for)
		var presses := randf() < 0.2
		if presses:
			game._input(InputEventKey.new())
		elif randf() < 0.5:
			game._input(InputEventMouseMotion.new())
		rested += delta
		game._hud._date.text = NOT_YET
		game._show_war(delta)
		var is_shown: bool = game._hud._date.text != NOT_YET
		holds = holds and is_shown == (presses or rested >= game.screens_rest_for)
		if is_shown:
			rested = 0.0
	check(holds, "the screens rest until there is something new")
	game.screens_rest_for = 0.0
