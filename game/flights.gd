class_name Flights
extends Control
## Every flight over the front, on top of a map. They move all the time, so the map below isn't drawn again for
## them.

## A line shows where a flight goes. It begins and ends this far from the middle of the sign, in pixels.
const AHEAD := Vector2(18.0, 32.0)
const BESIDE := Vector2(-30.0, 16.0)
const SIZE := 14
## The flights in the list of signs.
const SIGNS: Array[Array] = [
	["Our bombers", "interdiction", MapSigns.FINNISH],
	["Our fighters", "air_patrol", MapSigns.FINNISH],
	["Our reconnaissance", "reconnaissance", MapSigns.FINNISH],
	["Soviet bombers", "interdiction", MapSigns.SOVIET],
	["Soviet fighters", "air_patrol", MapSigns.SOVIET],
	["Soviet supply aircraft", "supply_drop", MapSigns.SOVIET],
]

var _flights: Array[Dictionary] = []
## Where a place on the ground is on the map.
var _spot: Callable
## What the list of signs covers. It lies on top of everything.
var _key: Callable


func _init(spot: Callable, key: Callable) -> void:
	_spot = spot
	_key = key
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	clip_contents = true
	set_anchors_preset(Control.PRESET_FULL_RECT)


## The sign of one of these flights in the list that explains them.
static func line(on: Control, flight: Array) -> Dictionary:
	return MapSigns.line(flight[0], func(at: Vector2) -> void: MapSigns.aircraft(on, at - Vector2(3.0, 3.0), flight[1], flight[2]), 0.7)


func show_flights(flights: Array[Dictionary]) -> void:
	if flights or _flights:
		queue_redraw()
	_flights = flights


func _draw() -> void:
	var font := get_theme_default_font()
	var covered: Rect2 = _key.call()
	for flight in _flights:
		var at: Vector2 = _spot.call(flight.at)
		if covered.has_area() and covered.grow(AHEAD.y).has_point(at):
			continue
		var color := MapSigns.FINNISH if flight.side == "finns" else MapSigns.SOVIET
		# North is up on the map.
		var ahead := Vector2(flight.ahead.x, -flight.ahead.y)
		draw_line(at + ahead * AHEAD.x, at + ahead * AHEAD.y, MapSigns.PAPER, 6.0, true)
		draw_line(at + ahead * AHEAD.x, at + ahead * AHEAD.y, color, 3.0, true)
		MapSigns.aircraft(self, at, flight.mission, color)
		var count := "%d + %d" % [flight.aircraft, flight.escort] if flight.escort else str(flight.aircraft)
		draw_string_outline(font, at + BESIDE, count, HORIZONTAL_ALIGNMENT_LEFT, -1.0, SIZE, 5, MapSigns.PAPER)
		draw_string(font, at + BESIDE, count, HORIZONTAL_ALIGNMENT_LEFT, -1.0, SIZE, color)
