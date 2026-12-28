class_name SituationMap
extends Control
## A map of the sector, or of a part of it. It shows only what the Reports say.

signal unit_pressed(unit: int)
signal place_pressed(place: Vector2i)

const FINNISH := Color(0.08, 0.22, 0.5)
const SOVIET := Color(0.55, 0.05, 0.05)
const PAPER := Color(0.97, 0.97, 0.94)
const INK := Color(0.12, 0.15, 0.2)
const CHOSEN := Color(1.0, 0.76, 0.2)
const FIRE := Color(0.75, 0.25, 0.0)
const ORDERED := Color(0.75, 0.3, 0.0)
## The platoon is where it was ordered to be if it is this close, in metres.
const ORDERED_WITHIN := 200.0
const PLATOON := Vector2(26.0, 18.0)
## Military signs for the enemy: a crossed box is infantry, and one with an oval is tanks.
const ENEMY := Vector2(24.0, 16.0)
const POINT := 18.0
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

## Each company with its platoons, when that was written, its losses, where it was sent, if it isn't
## there yet, and the Order for its last Patrol until it reports.
var _units: Array[Dictionary] = []
## Strategic Points, with who held them at the last midnight.
var _points: Array[Dictionary] = []
var _enemies: Array[Dictionary] = []
var _guns: Dictionary = {"missions": []}
var _chosen := -1
var _now := 0
var _ground: GroundMap
## The place that Enter picks.
var _target: Vector2
## Where the player's own platoon is, if they lead one.
var _own := Vector2.INF
## Where its Order wants it, and where it is marching to.
var _ordered_to := Vector2.INF
var _marches_to := Vector2.INF
## Whether it is too small for the times of Reports.
var is_small := false
## Where there is text already.
var _written: Array[Rect2] = []


func _init() -> void:
	_ground = GroundMap.new()
	_target = _ground.metres() / 2.0
	_ground.show_behind_parent = true
	_ground.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_ground)
	_ground.set_anchors_preset(Control.PRESET_FULL_RECT)


## Marks the player's platoon, where its Order wants it and where it is marching to, if it is.
func show_platoon(at: Vector2, ordered_to: Vector2, marches_to: Array[Vector2i]) -> void:
	var goal := Vector2(marches_to[0]) if marches_to else Vector2.INF
	if at == _own and ordered_to == _ordered_to and goal == _marches_to:
		return
	_own = at
	_ordered_to = ordered_to
	_marches_to = goal
	queue_redraw()


## Shows only the ground this close to a place, in metres.
func show_only_around(at: Vector2, reach: Vector2) -> void:
	var corner := (at - reach).clamp(Vector2.ZERO, _ground.metres() - reach * 2.0)
	_ground.shown = Rect2(corner, reach * 2.0)
	clip_contents = true
	queue_redraw()


## A chosen company of -1 chooses none.
func show_sector(units: Array[Dictionary], enemies: Array[Dictionary], points: Array[Dictionary], guns: Dictionary, chosen: int, now: int) -> void:
	# Marks fade too slowly to draw them more than once a minute.
	if units == _units and enemies == _enemies and points == _points and guns == _guns and chosen == _chosen and now / 60 == _now / 60:
		return
	_units = units
	_enemies = enemies
	_points = points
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
	for point in _points:
		_draw_point(point)
	for mission: Dictionary in _guns.missions:
		_draw_mission(mission)
	for enemies in _enemies:
		_draw_enemies(enemies)
	for unit in _units.size():
		if unit != _chosen:
			_draw_unit(unit)
	# On top, where nothing hides it.
	if _chosen >= 0:
		_draw_unit(_chosen)
	if _own.is_finite():
		_draw_own()
	for point in _points:
		_name_point(point)
	if picks_a_place:
		_draw_target()


## A flag for whoever held it at the last midnight, with a cross for the Finns and a crossed-out one
## for the Soviets. Major points stand in a ring.
func _draw_point(point: Dictionary) -> void:
	var at := spot(point.at)
	var color := FINNISH if point.held_by == "finns" else SOVIET
	if point.is_major:
		draw_circle(at, POINT, Color(PAPER, 0.8))
		draw_arc(at, POINT, 0.0, TAU, 40, color, 3.5, true)
	var foot := at + Vector2(-6.0, 10.0)
	var flag := Rect2(at + Vector2(-6.0, -10.0), Vector2(15.0, 11.0))
	draw_line(foot, flag.position, INK, 2.0)
	draw_rect(flag, color)
	if point.held_by == "finns":
		draw_line(flag.position + Vector2(0.0, 5.5), flag.position + Vector2(15.0, 5.5), PAPER, 2.5)
		draw_line(flag.position + Vector2(5.0, 0.0), flag.position + Vector2(5.0, 11.0), PAPER, 2.5)
	else:
		draw_line(flag.position, flag.end, PAPER, 2.0)
		draw_line(flag.position + Vector2(15.0, 0.0), flag.position + Vector2(0.0, 11.0), PAPER, 2.0)


## Unless the ground has its name already.
func _name_point(point: Dictionary) -> void:
	if _ground.has_name_at(point.at):
		return
	var at := spot(point.at)
	if at.y + POINT + SMALL < size.y:
		_write_below(at + Vector2(0.0, POINT + SMALL), point.name, INK)
	else:
		_write_above(at - Vector2(0.0, POINT), point.name, INK)


func _get_tooltip(at: Vector2) -> String:
	for point in _points:
		if spot(point.at).distance_to(at) <= POINT:
			var kind := "a major Strategic Point" if point.is_major else "a Strategic Point"
			var holder := "The Finns" if point.held_by == "finns" else "The Soviets"
			return "%s, %s. %s held it at midnight." % [point.name, kind, holder]
	return ""


func _draw_own() -> void:
	if _ordered_to.distance_to(_own) > ORDERED_WITHIN:
		var to := spot(_ordered_to)
		draw_dashed_line(spot(_own), to, ORDERED, 2.5, 9.0)
		draw_arc(to, 11.0, 0.0, TAU, 32, ORDERED, 3.0, true)
		_write_below(to + Vector2(0.0, 11.0 + SMALL), "Your Order", ORDERED)
	if _marches_to.is_finite():
		draw_dashed_line(spot(_own), spot(_marches_to), INK, 2.0, 5.0)
		draw_circle(spot(_marches_to), 4.0, INK)
	var box := Rect2(spot(_own) - PLATOON / 2.0, PLATOON)
	draw_rect(box.grow(5.0), INK)
	draw_rect(box.grow(3.0), CHOSEN)
	draw_rect(box, FINNISH)
	_write_above(spot(_own) - Vector2(0.0, PLATOON.y / 2.0 + 10.0), "Your platoon", INK)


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
	var left := _left_after(enemies.seen_at, ENEMY_FADES)
	var at := spot(enemies.at)
	var signs: Array[Callable] = []
	if enemies.men > 0:
		signs.append(_draw_infantry)
	if enemies.tanks > 0:
		signs.append(_draw_tanks)
	# Side by side, with the place in the middle.
	var apart := ENEMY.x + 5.0
	for index in signs.size():
		var middle := at + Vector2((index - (signs.size() - 1) / 2.0) * apart, 0.0)
		var box := Rect2(middle - ENEMY / 2.0, ENEMY)
		draw_rect(box.grow(1.5), Color(PAPER, left))
		draw_rect(box, Color(SOVIET, left))
		signs[index].call(box, Color(PAPER, left))
	_write_below(at + Vector2(0.0, ENEMY.y / 2.0 + 15.0), "%s, %s" % [WarText.clock(enemies.seen_at), WarText.enemies_in_short(enemies)], Color(SOVIET, left))


func _draw_infantry(box: Rect2, color: Color) -> void:
	draw_line(box.position, box.end, color, 1.5, true)
	draw_line(box.position + Vector2(box.size.x, 0.0), box.position + Vector2(0.0, box.size.y), color, 1.5, true)


func _draw_tanks(box: Rect2, color: Color) -> void:
	var oval: PackedVector2Array = []
	for step in 25:
		oval.append(box.get_center() + Vector2.from_angle(step * TAU / 24.0) * box.size * Vector2(0.36, 0.3))
	draw_polyline(oval, color, 1.5, true)


func _draw_unit(unit: int) -> void:
	var known := _units[unit]
	var platoons: Array[Vector2i] = known.platoons
	if platoons.is_empty():
		return
	var middle := spot(platoons[platoons.size() / 2])
	if "to" in known:
		draw_dashed_line(middle, spot(known.to), FINNISH, 2.5, 9.0)
		draw_arc(spot(known.to), 9.0, 0.0, TAU, 24, FINNISH, 2.5, true)
	if "patrol" in known:
		var goal := spot(known.patrol.to)
		draw_dashed_line(middle, goal, FINNISH, 1.5, 3.0)
		draw_arc(goal, 7.0, 0.0, TAU, 24, FINNISH, 1.5, true)
		_write_below(goal + Vector2(0.0, 7.0 + SMALL), "Patrol of the %s, ordered %s" % [WarText.UNITS[unit], WarText.clock(known.patrol.written_at)], FINNISH)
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
	if is_small:
		return
	var told := WarText.clock(known.written_at)
	if "losses" in known:
		told += ", %d men, %d lost" % [known.men, known.losses]
	_write_above(middle - Vector2(0.0, PLATOON.y / 2.0 + 10.0), told, INK)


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
	if not Rect2(Vector2.ZERO, size).has_point(at):
		return
	var font := get_theme_default_font()
	var wide := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, SMALL).x
	var corner := at - Vector2(wide / 2.0, SMALL)
	corner.x = clampf(corner.x, 0.0, size.x - wide)
	if corner.y + SMALL > size.y:
		corner.y = size.y - SMALL
		away = -SMALL
	var box := Rect2(corner, Vector2(wide, SMALL))
	while _written.any(box.intersects):
		box.position.y += away
	_written.append(box)
	var left := box.position + Vector2(0.0, SMALL)
	draw_string_outline(font, left, text, HORIZONTAL_ALIGNMENT_LEFT, -1, SMALL, 5, PAPER)
	draw_string(font, left, text, HORIZONTAL_ALIGNMENT_LEFT, -1, SMALL, Color(color, maxf(color.a, 0.8)))
