class_name SituationMap
extends Control
## The Branch General's map of the sector. It shows only what the Reports say.

signal unit_pressed(unit: int)
signal place_pressed(place: Vector2i)

const FINNISH := Color(0.08, 0.22, 0.5)
const SOVIET := Color(0.55, 0.05, 0.05)
const PAPER := Color(0.97, 0.97, 0.94)
const INK := Color(0.12, 0.15, 0.2)
const CHOSEN := Color(1.0, 0.76, 0.2)
const FIRE := Color(0.75, 0.25, 0.0)
const PLATOON := Vector2(26.0, 18.0)
const ENEMY := 11.0
## A click this close to a platoon chooses its company.
const CLOSE_ENOUGH := 26.0
const SMALL := 14
## How long it takes a mark to fade as far as it does, in seconds, and how much is left of it then.
const UNIT_FADES := 7200.0
const ENEMY_FADES := 3600.0
const FADED := 0.4
## Black is easier to read than white on anything lighter than this.
const LIGHT := 0.179
## How far one press of an arrow key moves the target, in metres.
const STEP := 100.0
const ARROWS: Dictionary[Key, Vector2] = {
	KEY_UP: Vector2(0.0, STEP),
	KEY_DOWN: Vector2(0.0, -STEP),
	KEY_LEFT: Vector2(-STEP, 0.0),
	KEY_RIGHT: Vector2(STEP, 0.0),
}

## Whether the next click picks a place instead of a company. The arrow keys and Enter pick one too.
var picks_a_place := false:
	set(picks):
		picks_a_place = picks
		mouse_default_cursor_shape = Control.CURSOR_CROSS if picks else Control.CURSOR_ARROW
		focus_mode = Control.FOCUS_ALL if picks else Control.FOCUS_NONE
		if picks:
			grab_focus()
		queue_redraw()

## Each company with its platoons, when that was written, its losses, and where it was sent, if it
## isn't there yet.
var _units: Array[Dictionary] = []
var _enemies: Array[Dictionary] = []
var _guns: Dictionary = {}
var _chosen := 0
var _now := 0
var _ground: GroundMap
## The place that Enter picks.
var _target: Vector2
## Where there is text already.
var _written: Array[Rect2] = []


func _init() -> void:
	_ground = GroundMap.new()
	_target = _ground.metres() / 2.0
	_ground.show_behind_parent = true
	_ground.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_ground)
	_ground.set_anchors_preset(Control.PRESET_FULL_RECT)


func show_sector(units: Array[Dictionary], enemies: Array[Dictionary], guns: Dictionary, chosen: int, now: int) -> void:
	# Marks fade too slowly to draw them more than once a minute.
	if units == _units and enemies == _enemies and guns == _guns and chosen == _chosen and now / 60 == _now / 60:
		return
	_units = units
	_enemies = enemies
	_guns = guns
	_chosen = chosen
	_now = now
	queue_redraw()


## Where a place on the ground is on this control.
func spot(at: Vector2) -> Vector2:
	return _ground.spot(at)


func _gui_input(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key and key.pressed and picks_a_place:
		_press(key.keycode)
		return
	var click := event as InputEventMouseButton
	if click == null or not click.pressed or click.button_index != MOUSE_BUTTON_LEFT:
		return
	if not _ground.is_on_the_map(click.position):
		return
	if picks_a_place:
		place_pressed.emit(_ground.place(click.position))
		return
	var unit := _unit_near(click.position)
	if unit >= 0:
		unit_pressed.emit(unit)


func _press(key: Key) -> void:
	if key in ARROWS:
		_target = (_target + ARROWS[key]).clamp(Vector2.ZERO, _ground.metres())
		queue_redraw()
	elif key in [KEY_ENTER, KEY_KP_ENTER]:
		place_pressed.emit(Vector2i(_target))
	else:
		return
	accept_event()


## The company with the platoon closest to this spot, or -1 if none is close enough.
func _unit_near(at: Vector2) -> int:
	var nearest := -1
	var closest := CLOSE_ENOUGH
	for unit in _units.size():
		for platoon: Vector2i in _units[unit].platoons:
			var distance := spot(platoon).distance_to(at)
			if distance < closest:
				nearest = unit
				closest = distance
	return nearest


func _draw() -> void:
	_written = _ground.name_boxes()
	for mission: Dictionary in _guns.missions:
		_draw_mission(mission)
	for enemies in _enemies:
		_draw_enemies(enemies)
	for unit in _units.size():
		if unit != _chosen:
			_draw_unit(unit)
	# On top, where nothing hides it.
	_draw_unit(_chosen)
	if picks_a_place:
		_draw_target()


func _draw_target() -> void:
	var at := spot(_target)
	for line: Array in [[PAPER, 6.0], [INK, 2.0]]:
		draw_arc(at, 12.0, 0.0, TAU, 32, line[0], line[1], true)
		for way: Vector2 in [Vector2.UP, Vector2.DOWN, Vector2.LEFT, Vector2.RIGHT]:
			draw_line(at + way * 6.0, at + way * 20.0, line[0], line[1])


func _draw_mission(mission: Dictionary) -> void:
	var at := spot(mission.at)
	var reach := _ground.pixels(_guns.reach)
	if mission.is_firing:
		draw_circle(at, reach, Color(FIRE, 0.35))
	draw_arc(at, reach, 0.0, TAU, 48, FIRE, 2.5, true)
	draw_line(at - Vector2(8.0, 0.0), at + Vector2(8.0, 0.0), FIRE, 2.0)
	draw_line(at - Vector2(0.0, 8.0), at + Vector2(0.0, 8.0), FIRE, 2.0)
	_write_below(at + Vector2(0.0, reach + 16.0), "Our guns fire" if mission.is_firing else "Our guns are told", FIRE)


func _draw_enemies(enemies: Dictionary) -> void:
	var left := _left_after(enemies.written_at, ENEMY_FADES)
	var at := spot(enemies.at)
	var grown := ENEMY + minf(enemies.men / 40.0, 7.0)
	var corners: PackedVector2Array = [at + Vector2(0.0, -grown), at + Vector2(grown, 0.0), at + Vector2(0.0, grown), at + Vector2(-grown, 0.0)]
	draw_colored_polygon(corners, Color(SOVIET, left))
	corners.append(corners[0])
	draw_polyline(corners, Color(PAPER, left), 1.5, true)
	_write_below(at + Vector2(0.0, grown + 15.0), "%s, %s" % [WarText.clock(enemies.written_at), WarText.enemies_in_short(enemies)], Color(SOVIET, left))


func _draw_unit(unit: int) -> void:
	var known := _units[unit]
	var platoons: Array[Vector2i] = known.platoons
	if platoons.is_empty():
		return
	var middle := spot(platoons[platoons.size() / 2])
	if "to" in known:
		draw_dashed_line(middle, spot(known.to), FINNISH, 2.5, 9.0)
		draw_arc(spot(known.to), 9.0, 0.0, TAU, 24, FINNISH, 2.5, true)
	var left := _left_after(known.written_at, UNIT_FADES)
	var fill := PAPER.lerp(FINNISH, left)
	var number := Color.BLACK if fill.srgb_to_linear().get_luminance() > LIGHT else Color.WHITE
	for platoon in platoons:
		var box := Rect2(spot(platoon) - PLATOON / 2.0, PLATOON)
		if unit == _chosen:
			draw_rect(box.grow(5.0), INK)
			draw_rect(box.grow(3.0), CHOSEN)
		draw_rect(box, fill)
		draw_string(get_theme_default_font(), box.position + Vector2(0.0, 14.0), str(unit + 1), HORIZONTAL_ALIGNMENT_CENTER, PLATOON.x, SMALL, number)
	_write_above(middle - Vector2(0.0, PLATOON.y / 2.0 + 10.0), "%s, %d lost" % [WarText.clock(known.written_at), known.losses], INK)


## How strong a mark still is.
func _left_after(written_at: int, fades: float) -> float:
	return lerpf(1.0, FADED, clampf((_now - written_at) / fades, 0.0, 1.0))


func _write_above(at: Vector2, text: String, color: Color) -> void:
	_write(at, text, color, -SMALL)


func _write_below(at: Vector2, text: String, color: Color) -> void:
	_write(at, text, color, SMALL)


## Centered on this spot, or as far from it as it takes to stay clear of other text. A light edge
## keeps it readable on any ground.
func _write(at: Vector2, text: String, color: Color, away: float) -> void:
	var font := get_theme_default_font()
	var wide := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, SMALL).x
	var box := Rect2(at - Vector2(wide / 2.0, SMALL), Vector2(wide, SMALL))
	while _written.any(box.intersects):
		box.position.y += away
	_written.append(box)
	var left := box.position + Vector2(0.0, SMALL)
	draw_string_outline(font, left, text, HORIZONTAL_ALIGNMENT_LEFT, -1, SMALL, 5, PAPER)
	draw_string(font, left, text, HORIZONTAL_ALIGNMENT_LEFT, -1, SMALL, Color(color, maxf(color.a, 0.8)))
