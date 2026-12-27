class_name SituationMap
extends Control
## The Branch General's map of the sector. It shows only what the Reports say.

signal unit_pressed(unit: int)

const SNOW := Color(0.86, 0.89, 0.93)
const WOODS := Color(0.62, 0.71, 0.68)
const FINNISH := Color(0.08, 0.22, 0.5)
const SOVIET := Color(0.5, 0.07, 0.06)
const INK := Color(0.12, 0.15, 0.2)
const CHOSEN := Color(0.95, 0.68, 0.15)
const UNIT := Vector2(76.0, 44.0)
## A unit can be clicked on its name and the two lines below it as well.
const CLICK_AREA := Rect2(-70.0, -50.0, 140.0, 116.0)
## How far down the map the front runs, and the units in reserve wait.
const LINE := 0.5
const RESERVE := 0.84
const SMALL := 15

## What there is to draw for each unit: where it is believed and expected to be, or -1, and two
## lines about its newest Report.
var _units: Array[Dictionary] = []
var _guns: Dictionary = {}
var _chosen := 0


func show_sector(units: Array[Dictionary], guns: Dictionary, chosen: int) -> void:
	if units == _units and guns == _guns and chosen == _chosen:
		return
	_units = units
	_guns = guns
	_chosen = chosen
	queue_redraw()


func _gui_input(event: InputEvent) -> void:
	var click := event as InputEventMouseButton
	if click == null or not click.pressed or click.button_index != MOUSE_BUTTON_LEFT:
		return
	for unit in _units.size():
		if CLICK_AREA.has_point(click.position - spot_of(unit)):
			unit_pressed.emit(unit)
			return


## The middle of this unit on the map.
func spot_of(unit: int) -> Vector2:
	var at: int = _units[unit].believed_at
	if at >= 0:
		return Vector2(_middle(at), size.y * LINE)
	var waiting := range(_units.size()).filter(func(other: int) -> bool: return _units[other].believed_at < 0)
	var place := waiting.find(unit) + 0.5
	return Vector2(size.x * place / waiting.size(), size.y * RESERVE)


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), SNOW)
	draw_rect(Rect2(0.0, 0.0, size.x, size.y * 0.24), WOODS)
	draw_rect(Rect2(0.0, size.y * (LINE - 0.04), size.x, size.y * (1.04 - LINE)), WOODS)
	_write(Vector2(16.0, 28.0), "Soviet woods", SOVIET)
	_write(Vector2(16.0, size.y * (RESERVE - 0.1)), "In reserve at Headquarters", FINNISH)
	for stretch in WarText.STRETCHES.size():
		_draw_stretch(stretch)
	for unit in _units.size():
		_draw_unit(unit)


func _draw_stretch(stretch: int) -> void:
	var middle := _middle(stretch)
	var line := size.y * LINE
	var left := middle - _width() / 2.0
	draw_dashed_line(Vector2(left + 8.0, line), Vector2(left + _width() - 8.0, line), FINNISH, 3.0, 12.0)
	_write_centered(Vector2(middle, size.y * 0.3), WarText.STRETCHES[stretch], INK, 20)
	if _guns.aimed_at == stretch:
		_write_centered(Vector2(middle, size.y * 0.36), "Our guns fire here", FINNISH)
	elif _guns.next == stretch:
		_write_centered(Vector2(middle, size.y * 0.36), "Our guns are turning here", FINNISH)
	if not _units.any(func(unit: Dictionary) -> bool: return unit.believed_at == stretch):
		_write_centered(Vector2(middle, line + 26.0), "Nobody reported here", SOVIET)
	var coming: PackedStringArray = []
	for unit in _units.size():
		if _units[unit].expected_at == stretch and _units[unit].believed_at != stretch:
			coming.append("%s ordered here" % WarText.UNITS[unit])
	for index in coming.size():
		_write_centered(Vector2(middle, line + 88.0 + 20.0 * index), coming[index], FINNISH)


func _draw_unit(unit: int) -> void:
	var middle := spot_of(unit)
	var box := Rect2(middle - UNIT / 2.0, UNIT)
	draw_rect(box, FINNISH)
	draw_line(box.position, box.end, SNOW, 2.0, true)
	draw_line(box.position + Vector2(0.0, UNIT.y), box.position + Vector2(UNIT.x, 0.0), SNOW, 2.0, true)
	if unit == _chosen:
		# The dark edge stands out from the snow and the woods.
		draw_rect(box.grow(4.0), INK, false, 8.0)
		draw_rect(box.grow(4.0), CHOSEN, false, 4.0)
	_write_centered(middle - Vector2(0.0, UNIT.y / 2.0 + 10.0), WarText.UNITS[unit], INK)
	_write_centered(middle + Vector2(0.0, UNIT.y / 2.0 + 20.0), _units[unit].news, INK)
	_write_centered(middle + Vector2(0.0, UNIT.y / 2.0 + 38.0), _units[unit].written, INK)


func _width() -> float:
	return size.x / WarText.STRETCHES.size()


func _middle(stretch: int) -> float:
	return (stretch + 0.5) * _width()


func _write(at: Vector2, text: String, color: Color) -> void:
	draw_string(get_theme_default_font(), at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, 18, color)


## Never wider than one stretch.
func _write_centered(at: Vector2, text: String, color: Color, height := SMALL) -> void:
	var left := at - Vector2(_width() / 2.0, 0.0)
	draw_string(get_theme_default_font(), left, text, HORIZONTAL_ALIGNMENT_CENTER, _width(), height, color)
