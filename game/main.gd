extends Node3D

const ALERTS: Dictionary[String, String] = {
	"shelling_began": "Shelling has begun. Time is back to normal speed.",
	"our_guns_fire": "Our guns are firing close to you. Keep your men away from where the shells land.",
	"attack_began": "Soviet infantry and tanks are coming out of the far trees. Keep down with C to let the tanks drive past.",
	"attack_over": "The attack is over. Press R to send a Report.",
	"overrun": "The Soviets have broken through you and gone on. Get your men somewhere safe, or strike them from behind.",
	"got_away": "You have got away from the Soviets, and they have lost sight of you.",
	"soviets_ahead": "Soviets ahead! They are holding their ground.",
	"place_reached": "You have arrived.",
	"tank_destroyed": "A Soviet tank has been destroyed.",
	"bunker_lost": "A tank has destroyed one of your bunkers.",
	"reserve_arrived": "The reserve squad has arrived. Press 4 to choose it.",
	"engineers_arrived": "Two engineers have arrived. They repair the wire wherever it is cut.",
	"wire_cut": "A shell has cut the telephone wire. You can ask for engineers in a Report.",
	"wire_repaired": "The telephone works again.",
	"radio_lost": "The radio is lost. You can ask for another in a Report.",
	"radio_man_arrived": "Another Radio Man has arrived.",
	"radio_recovered": "The radio works again.",
	"runner_presumed_dead": "A Runner hasn't come back. He is presumed dead, and your Report may be lost.",
	"order_arrived": "A new Order has arrived.",
	"report_demanded": "Headquarters demands a Report within the hour. Press R.",
	"caught_lying": "Headquarters has caught you in a lie. It will send no more help today.",
	"squad_disobeyed": "A squad won't do what you told it. Your men don't trust you enough.",
	"men_ran": "Some of your men are running. Run over to them to bring them back.",
	"squad_ran": "A whole squad is running to the rear.",
	"leader_fell": "You have been hit. Your men fight on without you.",
	"report_arrived": "A Report has arrived.",
	"battle_over": "The day is over.",
}
const RUN_KEYS: Dictionary[Key, Vector2] = {
	KEY_W: Vector2.UP,
	KEY_A: Vector2.LEFT,
	KEY_S: Vector2.DOWN,
	KEY_D: Vector2.RIGHT,
}
## The camera looks from this side, so up on screen is towards the far corner.
const CAMERA_SIDE := Vector3(0.579228, 0.573576, 0.579228)
## How far off it is, at least and for each metre that it shows, so that no ground is behind it.
const CAMERA_AWAY := 150.0
const AWAY_FOR_A_METRE := 1.2
## How many metres it shows from top to bottom: at first, at least and at most.
const SHOWS := 60.0
const SHOWS_LEAST := 25.0
const SHOWS_MOST := 340.0
const ZOOM_STEP := 1.15
## The arrow keys move the camera by this much of what it shows in a second.
const PANS := 0.9
const PAN_KEYS: Dictionary[Key, Vector2] = {
	KEY_UP: Vector2.UP,
	KEY_LEFT: Vector2.LEFT,
	KEY_DOWN: Vector2.DOWN,
	KEY_RIGHT: Vector2.RIGHT,
}
## Metres the camera looks ahead of the Platoon Leader, towards the enemy.
const LOOK_AHEAD := 16.0
const SCREEN_TO_GROUND := -PI / 4.0

@export var save_path := "user://war.json"

## Nothing until the player has chosen a Post.
var war: WarSession

## How far the camera looks ahead now, as x and z.
var _ahead := Vector2(0.0, -LOOK_AHEAD)
## Whether the camera stays with the Platoon Leader, and where it looks otherwise, as x and z.
var _follows := true
var _looks_at := Vector2.ZERO

@onready var _battlefield: BattlefieldView = $Battlefield
@onready var _camera: Camera3D = $Camera
@onready var _daylight: Daylight = $Daylight
@onready var _hud: Hud = $Hud
@onready var _leader: LeaderScreen = $LeaderScreen
@onready var _general: GeneralScreen = $GeneralScreen
@onready var _day_end: DayEnd = $DayEnd
@onready var _post_choice: PostChoice = $PostChoice


func _ready() -> void:
	_hud.pause_pressed.connect(toggle_pause)
	_hud.speed_pressed.connect(play_at)
	_hud.save_pressed.connect(save_war)
	_hud.load_pressed.connect(load_war)
	_hud.switch_pressed.connect(switch_post)
	_post_choice.chosen.connect(start_war)
	_day_end.new_war.connect(_choose_post)
	_day_end.next_day.connect(start_next_day)
	_day_end.switched.connect(switch_post)
	_leader.answered.connect(_on_answered)
	_leader.marched.connect(_on_marched)
	_general.surrendered.connect(_surrender)
	if war == null:
		_choose_post()
	else:
		_begin()


func _process(delta: float) -> void:
	if war == null:
		return
	if not war.is_general():
		_lead()
		_pan(delta)
	for alert in war.advance(delta):
		_hud.announce(ALERTS[alert])
		if alert == "order_arrived":
			war.set_paused(true)
			_leader.open_order()
		if alert == "battle_over":
			war.set_paused(true)
			_day_end.show_result(war)
	_show_war()


func _unhandled_input(event: InputEvent) -> void:
	var drag := event as InputEventMouseMotion
	if drag and drag.button_mask & MOUSE_BUTTON_MASK_MIDDLE and war != null and not war.is_general():
		var metres := _camera.size / get_viewport().get_visible_rect().size.y
		_look_around(-drag.relative * metres)
		return
	if war == null or not event.is_pressed() or event.is_echo():
		return
	if event is InputEventKey:
		_press((event as InputEventKey).keycode)
	elif event is InputEventMouseButton and not war.is_general():
		match (event as InputEventMouseButton).button_index:
			MOUSE_BUTTON_RIGHT:
				for squad in _present_chosen_squads():
					war.send_squad(squad, _spot_for(squad, _under_mouse()))
			MOUSE_BUTTON_WHEEL_UP:
				_zoom(1.0 / ZOOM_STEP)
			MOUSE_BUTTON_WHEEL_DOWN:
				_zoom(ZOOM_STEP)


func start_war(as_general: bool) -> void:
	war = WarSession.start(randi(), as_general)
	war.set_paused(true)
	_begin()


func start_next_day() -> void:
	war.next_day()
	if war.winner():
		_day_end.show_result(war)
	else:
		_begin()


## Takes over the other Post in the same battle.
func switch_post() -> void:
	if war == null or not war.can_switch():
		return
	war.switch_post()
	_begin()
	_hud.announce("You are the Branch General now. The AI leads your platoon." if war.is_general() else "You lead your platoon now. The AI commands the sector.")


func _surrender() -> void:
	war.surrender()
	war.set_paused(true)
	_day_end.show_result(war)


func toggle_pause() -> void:
	if _can_play():
		war.set_paused(not war.is_paused())


func play_at(speed: int) -> void:
	if _can_play():
		war.set_speed(speed)
		war.set_paused(false)


func save_war() -> void:
	if war == null:
		return
	var error := SaveFile.write(save_path, war.save())
	if error == OK:
		_hud.announce("War saved.")
	else:
		_hud.announce("The war wasn't saved: %s." % error_string(error))


func load_war() -> void:
	if not FileAccess.file_exists(save_path):
		_hud.announce("There is no saved war yet.")
		return
	var text := FileAccess.get_file_as_string(save_path)
	var error := FileAccess.get_open_error()
	if error != OK:
		_hud.announce("The saved war can't be opened: %s." % error_string(error))
		return
	var loaded := WarSession.start(0, false)
	var problem := loaded.load(text)
	if problem:
		_hud.announce("The saved war can't be opened. " + problem)
		return
	war = loaded
	_begin()
	_hud.announce("War loaded and paused.")


func _press(key: Key) -> void:
	match key:
		KEY_SPACE:
			toggle_pause()
		KEY_EQUAL, KEY_KP_ADD:
			_change_speed(1)
		KEY_MINUS, KEY_KP_SUBTRACT:
			_change_speed(-1)
		KEY_F5:
			save_war()
		KEY_F9:
			load_war()
		KEY_TAB:
			switch_post()
	if war.is_general():
		_press_as_general(key)
		return
	if war.leader_has_fallen() or war.ending():
		return
	match key:
		KEY_1, KEY_2, KEY_3, KEY_4:
			_leader.choose(key - KEY_1)
		KEY_5:
			_leader.choose(-1)
		KEY_F:
			for squad in _present_chosen_squads():
				war.call_squad(squad)
		KEY_C:
			_keep_down_or_open_fire()
		KEY_G:
			for squad in _present_chosen_squads():
				war.hunt_tank(squad)
		KEY_V:
			_follows = true
		KEY_H:
			_leader.show_or_hide_keys()
		KEY_R:
			_leader.open_report()
		KEY_M:
			_leader.show_or_hide_map()
		KEY_O:
			_leader.open_order()
			war.set_paused(true)


func _press_as_general(key: Key) -> void:
	match key:
		KEY_1, KEY_2, KEY_3, KEY_4, KEY_5, KEY_6, KEY_7, KEY_8, KEY_9:
			_general.choose(key - KEY_1)
		KEY_F1, KEY_F2, KEY_F3, KEY_F4:
			_general.show_level(key - KEY_F1)
		KEY_D:
			_general.pick_a_place_for("defend")
		KEY_A:
			_general.pick_a_place_for("attack")
		KEY_W:
			_general.pick_a_place_for("withdraw_to")
		KEY_P:
			_general.pick_a_place_for("patrol")
		KEY_G:
			_general.pick_a_place_for(GeneralScreen.GUNS)
		KEY_ESCAPE:
			_general.pick_a_place_for("")


## The chosen squads keep down, or open fire if all of them are down already.
func _keep_down_or_open_fire() -> void:
	var squads := _present_chosen_squads()
	var down := not squads.all(war.is_down)
	for squad in squads:
		war.keep_down(squad, down)


func _choose_post() -> void:
	war = null
	_day_end.hide()
	_leader.hide()
	_general.hide()
	_post_choice.show()


func _begin() -> void:
	_post_choice.hide()
	_day_end.hide()
	_leader.visible = not war.is_general()
	_general.visible = war.is_general()
	_battlefield.visible = not war.is_general()
	_hud.keep_messages_left(war.is_general())
	if war.is_general():
		_general.begin(war)
	else:
		_follows = true
		_leader.begin(war)
	_show_war()
	if war.ending():
		_day_end.show_result(war)


func _on_answered() -> void:
	war.set_paused(false)


func _on_marched(to: Vector2i) -> void:
	if war.is_fighting():
		_hud.announce("You can't march off in the middle of a fight. Run back with WASD to get away.")
		return
	war.march(to)
	_hud.announce("The whole platoon is on its way %s. Press WASD to stop." % WarText.where(to))


## Time stands still while the Order waits for an answer, and once the day is over.
func _can_play() -> bool:
	return war != null and not war.ending() and not _leader.waits_for_an_answer()


func _change_speed(by: int) -> void:
	var speeds := WarSession.speeds()
	var index := clampi(speeds.find(war.speed()) + by, 0, speeds.size() - 1)
	play_at(speeds[index])


func _lead() -> void:
	var run := Vector2.ZERO
	for key in RUN_KEYS:
		if Input.is_physical_key_pressed(key):
			run += RUN_KEYS[key]
	war.walk(run.normalized().rotated(SCREEN_TO_GROUND))
	var over_a_panel := get_viewport().gui_get_hovered_control() != null
	if Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT) and not war.is_paused() and not over_a_panel:
		war.shoot(_under_mouse())


func _present_chosen_squads() -> Array[int]:
	var present := war.squad_strengths().size()
	return _leader.chosen_squads.filter(func(squad: int) -> bool: return squad < present)


## Several squads sent to one spot line up side by side.
func _spot_for(squad: int, target: Vector2) -> Vector2:
	var squads := _present_chosen_squads()
	var place := squads.find(squad) - (squads.size() - 1) / 2.0
	return target + war.along_the_line() * place * 36.0


## Where the mouse points at the ground, as x and z.
func _under_mouse() -> Vector2:
	var mouse := get_viewport().get_mouse_position()
	var from := _camera.project_ray_origin(mouse)
	var along := _camera.project_ray_normal(mouse)
	var ground := Vector3.ZERO
	# The hills are gentle, so each try comes much closer.
	for _try in 6:
		var height := WarSession.ground_height(Vector2(ground.x, ground.z))
		ground = from + along * ((height - from.y) / along.y)
	return Vector2(ground.x, ground.z)


## The arrow keys move the camera away from the Platoon Leader. Nobody moves with it.
func _pan(delta: float) -> void:
	if _leader.uses_the_arrow_keys():
		return
	var way := Vector2.ZERO
	for key in PAN_KEYS:
		if Input.is_physical_key_pressed(key):
			way += PAN_KEYS[key]
	if way:
		_look_around(way.normalized() * PANS * delta * _camera.size)


## Moves the camera over the ground, by metres to the right and down the screen.
func _look_around(by: Vector2) -> void:
	_follows = false
	# The camera looks down at an angle, so the ground is longer than it looks from top to bottom.
	by.y /= CAMERA_SIDE.y
	var size := Vector2(WarSession.map_size())
	_looks_at = (_looks_at + by.rotated(SCREEN_TO_GROUND)).clamp(Vector2(-size.x, 0.0), Vector2(0.0, size.y))


func _zoom(by: float) -> void:
	_camera.size = clampf(_camera.size * by, SHOWS_LEAST, SHOWS_MOST)


func _show_war() -> void:
	var time := war.unix_time()
	_daylight.show_time(time)
	_hud.show_clock(time, war.speed(), war.is_paused())
	_hud.offer_the_other_post(war.is_general(), war.can_switch())
	if war.is_general():
		_general.show_war()
		return
	_leader.show_war()
	_ahead = _ahead.lerp(war.along_the_line().rotated(-PI / 2.0) * LOOK_AHEAD, 0.1)
	if _follows:
		_looks_at = war.leader_spot() + _ahead
	_battlefield.show_moving(war, _present_chosen_squads(), _looks_at)
	_aim_the_camera()


func _aim_the_camera() -> void:
	var away := CAMERA_AWAY + _camera.size * AWAY_FOR_A_METRE
	var ground := Vector3(_looks_at.x, WarSession.ground_height(_looks_at), _looks_at.y)
	_camera.position = ground + CAMERA_SIDE * away
	_camera.far = away * 2.5
	_daylight.cast_shadows_up_to(away + _camera.size * 1.5)
