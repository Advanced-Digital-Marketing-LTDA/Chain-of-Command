class_name Flights
extends Control
## Every flight over the front, on top of a map. They move all the time, so the map below isn't drawn again for
## them.

## A line shows where a flight goes. It begins and ends this far from the middle of the sign, in pixels.
const AHEAD := Vector2(18.0, 32.0)
const BESIDE := Vector2(-30.0, 16.0)
const SIZE := 14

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
		var color := MapSigns.FINNISH if flight.side == "finns" else MapSigns.SOVIET
		# North is up on the map.
		var ahead := Vector2(flight.ahead.x, -flight.ahead.y)
		draw_line(at + ahead * AHEAD.x, at + ahead * AHEAD.y, MapSigns.PAPER, 6.0, true)
		draw_line(at + ahead * AHEAD.x, at + ahead * AHEAD.y, color, 3.0, true)
		MapSigns.aircraft(self, at, flight.mission, color)
		var count := str(flight.aircraft)
		draw_string_outline(font, at + BESIDE, count, HORIZONTAL_ALIGNMENT_LEFT, -1.0, SIZE, 5, MapSigns.PAPER)
		draw_string(font, at + BESIDE, count, HORIZONTAL_ALIGNMENT_LEFT, -1.0, SIZE, color)
