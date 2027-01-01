class_name IsthmusView
extends Node3D
## The whole Karelian Isthmus through the eyes of someone who skis over it. The ground around them is prepared
## in the background, and everything is drawn from a point nearby, which moves on with them.

signal left
## Something of the player's own is heard, by the names of `Sounds`.
signal sounded(sound: String)
signal told(message: String)

## A few flakes from a sky with some clouds.
const WEATHER := {"clouds": 0.3, "visibility": INF, "snowfall": 0.2, "wind": 3.0}
## Noon on the day that the attack on Summa began.
const TIME := -948024000
## How far the light turns, in degrees, so that the sun stands in the south at noon.
const SUN_TURNS := 111.3
## Where the player starts, on the map: on the road through Summa.
const STARTS_AT := Vector2(38300.0, 50900.0)
## How far one sees on a clear day, in metres.
const SEES := 10000.0
const EYES := 1.65
## Faster than this, the ground could not keep up.
const FASTEST := 240
## Seconds without the mouse until someone who marches looks where they go, and how fast they turn there.
const LOOKS_AHEAD_AFTER := 1.5
const TURNS_AHEAD := 2.5
const STEP := 0.98
const PANEL := 300.0
## Where the bar at the top of the screen ends.
const BELOW_THE_BAR := 60.0
const SMALL_MAP_SHOWS := 6000.0
const NAMED_WITHIN := 1500.0
const POINTS: Array[String] = ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"]
const RUN_KEYS: Dictionary[Key, Vector2] = {
	KEY_W: Vector2.UP,
	KEY_A: Vector2.LEFT,
	KEY_S: Vector2.DOWN,
	KEY_D: Vector2.RIGHT,
}
const KEYS := "WASD skis, M opens the map to march (click, or arrows and Enter), - and = change the speed, Space pauses, Esc leaves."

var walk := IsthmusWalk.start(STARTS_AT)
## Seconds that pass in a real one.
var speed := 1
var is_paused := false:
	set(paused):
		is_paused = paused
		_hold_the_mouse()

var _daylight: Daylight
var _eyes := Camera3D.new()
var _snow := FallingSnow.new()
var _ground: IsthmusGround
var _heading := 0.0
var _pitch := 0.0
var _since_turned := 0.0
var _walked := 0.0
var _names := IsthmusWalk.names()
var _screen := CanvasLayer.new()
var _compass := Control.new()
var _where: Label
var _small: IsthmusMap
var _big: IsthmusMap


func _init(daylight: Daylight) -> void:
	_daylight = daylight


func _ready() -> void:
	_ground = IsthmusGround.new(walk)
	for shown: Node3D in [_ground, _snow, _eyes]:
		add_child(shown)
	_eyes.near = 0.05
	_eyes.fov = FirstPerson.SEES
	_eyes.make_current()
	_daylight.sees_by_day = SEES
	_daylight.show_haze(true)
	IsthmusPicture.waters = IsthmusPicture.FROZEN
	_daylight.show_weather(Daylight.USUAL, WEATHER)
	_daylight.show_time(TIME)
	_eyes.far = _daylight.haze().y
	_ground.reaches_far = _daylight.haze().y
	_daylight.rotation_degrees.y = SUN_TURNS
	_daylight.cast_shadows_up_to(130.0)
	_build_the_screen()
	_hold_the_mouse()


func _exit_tree() -> void:
	_daylight.sees_by_day = Daylight.SEES_BY_DAY
	_daylight.rotation_degrees.y = 0.0
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE


func _process(delta: float) -> void:
	var was := walk.place()
	if not is_paused:
		_ski(delta * speed)
	_since_turned += delta
	var here := walk.place()
	_look_ahead(here - was, delta)
	_step_on(here.distance_to(was))
	_measure_from_closer()
	_ground.load_around(here)
	var bob := sin(_walked * 3.2) * 0.02 if speed == 1 else 0.0
	_eyes.position = walk.at() + Vector3.UP * (EYES + bob)
	_eyes.rotation = Vector3(_pitch, _heading, 0.0)
	_snow.fall(_eyes.position, _daylight.on_everything(), is_paused, WEATHER)
	_compass.queue_redraw()
	_small.look_at(here, _heading)
	_big.look_at(here, _heading)
	_where.text = _tell_where(here)


func go_at(new_speed: int) -> void:
	if new_speed > FASTEST:
		told.emit("Here you ski up to %d times as fast." % FASTEST)
	speed = mini(new_speed, FASTEST)
	is_paused = false


## In first person the mouse belongs to the player's eyes, whatever is under it.
func _input(event: InputEvent) -> void:
	if Input.mouse_mode != Input.MOUSE_MODE_CAPTURED or not event is InputEventMouse:
		return
	get_viewport().set_input_as_handled()
	var moved := event as InputEventMouseMotion
	if moved:
		_since_turned = 0.0
		_heading = wrapf(_heading - moved.screen_relative.x * FirstPerson.TURNS, -PI, PI)
		_pitch = clampf(_pitch - moved.screen_relative.y * FirstPerson.TURNS, -FirstPerson.STEEPEST, FirstPerson.STEEPEST)


func _unhandled_input(event: InputEvent) -> void:
	if not event is InputEventKey or not event.is_pressed() or event.is_echo():
		return
	var speeds: Array = Array(WarSession.speeds()).filter(func(it: int) -> bool: return it <= FASTEST)
	match (event as InputEventKey).keycode:
		KEY_M:
			_show_the_big_map(not _big.visible)
		KEY_ESCAPE when _big.visible:
			_show_the_big_map(false)
		KEY_ESCAPE:
			left.emit()
		KEY_SPACE:
			is_paused = not is_paused
		KEY_EQUAL, KEY_KP_ADD:
			go_at(speeds[mini(speeds.find(speed) + 1, speeds.size() - 1)])
		KEY_MINUS, KEY_KP_SUBTRACT:
			go_at(speeds[maxi(speeds.find(speed) - 1, 0)])


func _hold_the_mouse() -> void:
	var holds := not is_paused and not _big.visible
	Input.mouse_mode = Input.MOUSE_MODE_CAPTURED if holds else Input.MOUSE_MODE_VISIBLE


func _show_the_big_map(shows: bool) -> void:
	_big.visible = shows
	_small.visible = not shows
	if shows:
		_big.begin_at(walk.place())
	_hold_the_mouse()


func _on_picked(at: Vector2) -> void:
	walk.march(at)
	is_paused = false
	_show_the_big_map(false)


func _ski(seconds: float) -> void:
	var run := Vector2.ZERO
	for key in RUN_KEYS:
		if Input.is_physical_key_pressed(key):
			run += RUN_KEYS[key]
	if run:
		walk.go(run.rotated(-_heading), seconds)
	else:
		walk.follow(seconds)


## Someone who marches and leaves the mouse alone looks where they go.
func _look_ahead(moved: Vector2, delta: float) -> void:
	if not walk.is_marching() or moved.is_zero_approx() or _since_turned < LOOKS_AHEAD_AFTER:
		return
	var goes := Vector2(-moved.x, moved.y)
	var turns := 1.0 - exp(-TURNS_AHEAD * delta)
	_heading = lerp_angle(_heading, atan2(-goes.x, -goes.y), turns)
	_pitch = lerpf(_pitch, 0.0, turns)


func _step_on(metres: float) -> void:
	var steps := floori(_walked / STEP)
	_walked += metres
	if speed == 1 and floori(_walked / STEP) > steps:
		sounded.emit("step")


func _measure_from_closer() -> void:
	if _ground.come_closer():
		_snow.restart()


func _build_the_screen() -> void:
	_screen.layer = 0
	add_child(_screen)
	_compass.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_screen.add_child(_compass)
	_compass.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_compass.draw.connect(func() -> void: EyeLevel.draw_compass(_compass, _heading))
	_small = IsthmusMap.new(walk, 0)
	_small.metres = SMALL_MAP_SHOWS / PANEL
	_small.custom_minimum_size = Vector2.ONE * PANEL
	Ui.panel(_screen, Control.PRESET_BOTTOM_RIGHT).add_child(_small)
	var stack := Ui.panel(_screen, Control.PRESET_BOTTOM_LEFT)
	_where = Ui.label("", &"TitleLabel")
	stack.add_child(_where)
	stack.add_child(Ui.label(KEYS))
	_big = IsthmusMap.new(walk, 1)
	_big.can_be_moved = true
	_big.picked.connect(_on_picked)
	_big.hide()
	_screen.add_child(_big)
	_big.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_big.offset_top = BELOW_THE_BAR


## The nearest place with a name, and how far off it is.
func _tell_where(here: Vector2) -> String:
	var nearest: Dictionary = {}
	var away := INF
	for named: Dictionary in _names:
		var far := here.distance_to(named.at)
		if named.kind == "place" and far < away:
			away = far
			nearest = named
	if away < NAMED_WITHIN:
		return nearest.name
	var from_there: Vector2 = here - nearest.at
	var bearing := fposmod(atan2(from_there.x, from_there.y), TAU)
	return "%.0f km %s of %s" % [away / 1000.0, POINTS[roundi(bearing / TAU * 8.0) % 8], nearest.name]
