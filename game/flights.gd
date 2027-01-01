class_name Flights
extends Control
## Every flight over the front, on top of a map. They move all the time, so the map below isn't drawn again for
## them.

const FINNISH := CorpsMap.FINNISH
const SOVIET := CorpsMap.SOVIET
const PAPER := IsthmusMap.PAPER
## The outline of an aircraft that flies up, for wings of 1 to each side.
const SHAPE: Array[Vector2] = [
	Vector2(0.0, -1.0), Vector2(0.16, -0.35), Vector2(1.0, 0.0), Vector2(1.0, 0.22), Vector2(0.16, 0.15),
	Vector2(0.12, 0.65), Vector2(0.4, 0.85), Vector2(0.4, 1.0), Vector2(-0.4, 1.0), Vector2(-0.4, 0.85),
	Vector2(-0.12, 0.65), Vector2(-0.16, 0.15), Vector2(-1.0, 0.22), Vector2(-1.0, 0.0), Vector2(-0.16, -0.35),
]
## How long a wing is, in pixels. Bombers are the biggest.
const WING: Dictionary[String, float] = {"strike": 13.0, "fighters": 9.0, "reconnaissance": 9.0}

var _flights: Array[Dictionary] = []
var _map: IsthmusMap


func _init(map: IsthmusMap) -> void:
	_map = map
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	clip_contents = true
	set_anchors_preset(Control.PRESET_FULL_RECT)


func show_flights(flights: Array[Dictionary]) -> void:
	if flights or _flights:
		queue_redraw()
	_flights = flights


func _draw() -> void:
	var font := get_theme_default_font()
	for flight in _flights:
		var at := _map.spot(flight.at)
		var color := FINNISH if flight.side == "finns" else SOVIET
		# North is up on the map.
		var turned := Vector2(flight.ahead.x, -flight.ahead.y).angle() + PI / 2.0
		var outline := PackedVector2Array()
		for corner in SHAPE:
			outline.append(at + (corner * WING[flight.mission]).rotated(turned))
		draw_colored_polygon(outline, color)
		outline.append(outline[0])
		draw_polyline(outline, PAPER, 1.5, true)
		var beside := at + Vector2(WING[flight.mission] + 3.0, 5.0)
		var count := str(flight.aircraft)
		draw_string_outline(font, beside, count, HORIZONTAL_ALIGNMENT_LEFT, -1.0, 14, 5, PAPER)
		draw_string(font, beside, count, HORIZONTAL_ALIGNMENT_LEFT, -1.0, 14, color)
