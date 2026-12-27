extends Node3D

const SHELLING_MESSAGE := "Shelling has begun. Time is back to normal speed."

@export var save_path := "user://war.json"

var war: WarSession = WarSession.start(randi())

@onready var _battlefield: BattlefieldView = $Battlefield
@onready var _daylight: Daylight = $Daylight
@onready var _hud: Hud = $Hud


func _ready() -> void:
	_hud.pause_pressed.connect(toggle_pause)
	_hud.speed_pressed.connect(play_at)
	_hud.save_pressed.connect(save_war)
	_hud.load_pressed.connect(load_war)
	_battlefield.show_ground(war)
	_show_war()


func _process(delta: float) -> void:
	if war.advance(delta):
		_hud.announce(SHELLING_MESSAGE)
	_show_war()


func _unhandled_key_input(event: InputEvent) -> void:
	if not event.is_pressed() or event.is_echo():
		return
	match (event as InputEventKey).keycode:
		KEY_SPACE:
			toggle_pause()
		KEY_1, KEY_2, KEY_3, KEY_4:
			play_at(WarSession.speeds()[(event as InputEventKey).keycode - KEY_1])
		KEY_F5:
			save_war()
		KEY_F9:
			load_war()


func toggle_pause() -> void:
	war.set_paused(not war.is_paused())


func play_at(speed: int) -> void:
	war.set_speed(speed)
	war.set_paused(false)


func save_war() -> void:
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
	var problem := war.load(text)
	if problem:
		_hud.announce("The saved war can't be opened. " + problem)
		return
	_battlefield.show_ground(war)
	_hud.announce("War loaded and paused.")


func _show_war() -> void:
	var time := war.unix_time()
	_battlefield.show_craters(war)
	_daylight.show_time(time)
	_hud.show_clock(time, war.speed(), war.is_paused())
