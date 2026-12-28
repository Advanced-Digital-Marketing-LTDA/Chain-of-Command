class_name GroundMap
extends Control
## The ground around Summa and Lähde, drawn from above with north at the top.

const COLORS: Dictionary[String, Color] = {
	"woods": Color(0.66, 0.74, 0.67),
	"open": Color(0.93, 0.93, 0.89),
	"swamp": Color(0.76, 0.79, 0.68),
	"ice": Color(0.74, 0.86, 0.94),
	"village": Color(0.9, 0.82, 0.72),
}
const TREE := Color(0.44, 0.57, 0.48)
const REED := Color(0.5, 0.56, 0.42)
const ROAD := Color(0.55, 0.4, 0.27)
const RIVER := Color(0.42, 0.63, 0.8)
const CONTOUR := Color(0.62, 0.45, 0.3)
const TRENCH := Color(0.08, 0.22, 0.5)
const INK := Color(0.12, 0.15, 0.2)
const HOUSE := Color(0.35, 0.25, 0.2)
## Metres between the marks for trees and reeds.
const MARKS_APART := 190
const NAME_HEIGHT := 17
## How close a place is to a name on the ground that it needs none of its own, in metres.
const NAMED_WITHIN := 300.0

## The part of the ground that is shown, in metres from its south-western corner.
var shown: Rect2:
	set(part):
		shown = part
		queue_redraw()

var _terrain := WarSession.terrain()


func _init() -> void:
	shown = Rect2(Vector2.ZERO, metres())
	clip_contents = true


func _draw() -> void:
	draw_rect(Rect2(spot(Vector2(0.0, metres().y)), metres() * _scale()), COLORS.woods)
	for area: Dictionary in _terrain.areas:
		draw_colored_polygon(_spots(area.corners), COLORS[area.ground])
	_draw_marks()
	for hill: Dictionary in _terrain.hills:
		for part: float in [1.0, 0.65, 0.3]:
			draw_arc(spot(hill.top), hill.reach * part * _scale(), 0.0, TAU, 48, CONTOUR, 1.5, true)
	for river: PackedVector2Array in _terrain.rivers:
		draw_polyline(_spots(river), RIVER, 4.0, true)
	for road: PackedVector2Array in _terrain.roads:
		draw_polyline(_spots(road), ROAD, 3.0, true)
	for trench: PackedVector2Array in _terrain.trenches:
		_draw_trench(_spots(trench))
	for named: Dictionary in _terrain.names:
		_draw_name(named.name, spot(named.at))
	_draw_scale()


## Where a place on the ground is on this control.
func spot(at: Vector2) -> Vector2:
	return _corner() + Vector2(at.x - shown.position.x, shown.end.y - at.y) * _scale()


## The place on the ground under a spot on this control.
func place(at: Vector2) -> Vector2i:
	var from_corner := (at - _corner()) / _scale()
	return Vector2i(Vector2(shown.position.x + from_corner.x, shown.end.y - from_corner.y).round())


func is_on_the_map(at: Vector2) -> bool:
	return Rect2(_corner(), shown.size * _scale()).has_point(at)


## Where the names of places are written.
func name_boxes() -> Array[Rect2]:
	var boxes: Array[Rect2] = []
	for named: Dictionary in _terrain.names:
		boxes.append(_name_box(named.name, spot(named.at)))
	return boxes


## Whether the ground has a name written next to this place, such as Lähde by its road junction.
func has_name_at(place: Vector2) -> bool:
	return _terrain.names.any(func(named: Dictionary) -> bool: return place.distance_to(named.at) < NAMED_WITHIN)


## A length on the ground, in metres, in pixels.
func pixels(length: float) -> float:
	return length * _scale()


## How far the map reaches east and north.
func metres() -> Vector2:
	return _terrain.size


func _scale() -> float:
	return minf(size.x / shown.size.x, size.y / shown.size.y)


func _corner() -> Vector2:
	return (size - shown.size * _scale()) / 2.0


func _spots(places: PackedVector2Array) -> PackedVector2Array:
	var spots: PackedVector2Array = []
	for at in places:
		spots.append(spot(at))
	return spots


## The kind of ground here. Later areas lie on top of earlier ones.
func _ground(at: Vector2) -> String:
	var ground := "woods"
	for area: Dictionary in _terrain.areas:
		if Geometry2D.is_point_in_polygon(at, area.corners):
			ground = area.ground
	return ground


func _draw_marks() -> void:
	var moved := RandomNumberGenerator.new()
	moved.seed = 1939
	for east in range(MARKS_APART / 2, int(metres().x) - MARKS_APART / 2, MARKS_APART):
		for north in range(MARKS_APART / 2, int(metres().y) - MARKS_APART / 2, MARKS_APART):
			var at := Vector2(east + moved.randf_range(-40.0, 40.0), north + moved.randf_range(-40.0, 40.0))
			var here := spot(at)
			match _ground(at):
				"woods":
					draw_colored_polygon([here + Vector2(0.0, -6.0), here + Vector2(4.0, 4.0), here + Vector2(-4.0, 4.0)], TREE)
				"swamp":
					draw_line(here - Vector2(6.0, 0.0), here + Vector2(6.0, 0.0), REED, 1.5)
					draw_line(here, here - Vector2(0.0, 5.0), REED, 1.5)
				"village":
					draw_rect(Rect2(here - Vector2(4.0, 3.0), Vector2(8.0, 6.0)), HOUSE)


## A line with teeth on the side that the Soviets come from.
func _draw_trench(spots: PackedVector2Array) -> void:
	draw_polyline(spots, TRENCH, 2.5, true)
	for index in spots.size() - 1:
		var from := spots[index]
		var along := from.direction_to(spots[index + 1])
		var out := along.orthogonal() if along.orthogonal().y > 0.0 else -along.orthogonal()
		for far in range(6, int(from.distance_to(spots[index + 1])), 12):
			draw_line(from + along * far, from + along * far + out * 5.0, TRENCH, 2.0)


func _draw_name(text: String, at: Vector2) -> void:
	var left := _name_box(text, at).position + Vector2(0.0, NAME_HEIGHT)
	draw_circle(at, 3.0, INK)
	draw_string_outline(get_theme_default_font(), left, text, HORIZONTAL_ALIGNMENT_LEFT, -1, NAME_HEIGHT, 6, COLORS.open)
	draw_string(get_theme_default_font(), left, text, HORIZONTAL_ALIGNMENT_LEFT, -1, NAME_HEIGHT, INK)


## To the right of the place, or to the left if it would leave the map.
func _name_box(text: String, at: Vector2) -> Rect2:
	var wide := get_theme_default_font().get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, NAME_HEIGHT).x
	var box := Rect2(at + Vector2(8.0, -8.0 - NAME_HEIGHT), Vector2(wide, NAME_HEIGHT))
	if not is_on_the_map(box.end):
		box.position.x = at.x - 8.0 - wide
	return box


func _draw_scale() -> void:
	var right := spot(Vector2(shown.end.x - 150.0, shown.position.y + 150.0))
	var left := right - Vector2(pixels(1000.0), 0.0)
	draw_line(left, right, INK, 3.0)
	draw_string(get_theme_default_font(), left - Vector2(0.0, 8.0), "1 km", HORIZONTAL_ALIGNMENT_CENTER, right.x - left.x, 15, INK)
