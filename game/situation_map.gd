class_name SituationMap
extends Control
## The Branch General's map. It shows only what the newest Report says.

const SNOW := Color(0.86, 0.89, 0.93)
const WOODS := Color(0.62, 0.71, 0.68)
const FINNISH := Color(0.08, 0.22, 0.5)
const SOVIET := Color(0.5, 0.07, 0.06)
const INK := Color(0.12, 0.15, 0.2)

## The newest Report that has arrived. Empty before the first one.
var _newest: Dictionary = {}
var _withdrawn := false
## What is known of the reserve. Empty until it is sent.
var _reserve := ""


func show_news(newest: Dictionary, withdrawn: bool, reserve: String) -> void:
	if newest == _newest and withdrawn == _withdrawn and reserve == _reserve:
		return
	_newest = newest
	_withdrawn = withdrawn
	_reserve = reserve
	queue_redraw()


func _draw() -> void:
	var middle := size / 2.0
	draw_rect(Rect2(Vector2.ZERO, size), SNOW)
	draw_rect(Rect2(0.0, 0.0, size.x, size.y * 0.34), WOODS)
	draw_rect(Rect2(0.0, size.y * 0.58, size.x, size.y * 0.42), WOODS)
	_write(Vector2(24.0, 40.0), "Soviet woods", SOVIET)
	_write(Vector2(24.0, size.y * 0.5), "Open field", INK)
	for lane: float in [-0.25, 0.0, 0.25]:
		var start := Vector2(middle.x + size.x * lane, size.y * 0.14)
		var end := start + Vector2(0.0, size.y * 0.16)
		draw_line(start, end, SOVIET, 5.0, true)
		draw_colored_polygon([end + Vector2(-12.0, 0.0), end + Vector2(12.0, 0.0), end + Vector2(0.0, 18.0)], SOVIET)

	var line := size.y * 0.63
	draw_dashed_line(Vector2(size.x * 0.12, line), Vector2(size.x * 0.88, line), FINNISH, 3.0, 12.0)
	var platoon := Vector2(middle.x, size.y * 0.84 if _withdrawn else line)
	draw_rect(Rect2(platoon - Vector2(38.0, 22.0), Vector2(76.0, 44.0)), FINNISH)
	draw_line(platoon + Vector2(-38.0, -22.0), platoon + Vector2(38.0, 22.0), SNOW, 2.0, true)
	draw_line(platoon + Vector2(-38.0, 22.0), platoon + Vector2(38.0, -22.0), SNOW, 2.0, true)
	var state := "The platoon. No Report yet"
	if _newest:
		state = "%s, as written at %s" % [WarText.CLAIMS[_newest.read_claim], WarText.clock(_newest.written_at)]
	_write(platoon + Vector2(-38.0, 50.0), state, INK)
	_write(Vector2(24.0, size.y - 24.0), _reserve, FINNISH)


func _write(at: Vector2, text: String, color: Color) -> void:
	draw_string(get_theme_default_font(), at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, 20, color)
