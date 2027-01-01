class_name GroundMap
extends Control
## The ground of the war, drawn from above with north at the top: Summa line by line, and the Isthmus as a
## picture that is made in the background.

const TREE := Color(0.44, 0.57, 0.48)
const REED := Color(0.5, 0.56, 0.42)
const CONTOUR := Color(0.62, 0.45, 0.3)
const INK := Color(0.12, 0.15, 0.2)
const HOUSE := Color(0.35, 0.25, 0.2)
## Metres between the marks for trees and reeds on the whole map, and the pixels they need at least.
const MARKS_APART := 190
const MARKS_NEED := 26.0
## From here on every tree is drawn where it stands, in pixels for a metre.
const SHOWS_TREES := 1.0
## The trees of the ground are asked for in squares this wide, in metres.
const SQUARE := 100
## How wide roads, rivers and trenches are, in metres.
const ROAD_WIDTH := 6.0
const RIVER_WIDTH := 10.0
const TRENCH_WIDTH := 4.0
const HOUSE_SIZE := Vector2(8.0, 6.0)
## The closest look, in metres from west to east.
const CLOSEST := 100.0
## Lengths for the scale, in metres.
const LENGTHS: Array[int] = [20000, 10000, 5000, 2000, 1000, 500, 200, 100, 50, 20, 10]
const NAME_HEIGHT := 17
## How close a place is to a name on the ground that it needs none of its own, in metres.
const NAMED_WITHIN := 300.0
const SAME_NAME_WITHIN := 6000.0

## The part of the ground that is shown, in metres from its south-western corner.
var shown: Rect2:
	set(part):
		shown = part
		queue_redraw()

## The Strategic Points, which have signs of their own.
var points: Array[Vector2] = []:
	set(places):
		if places != points:
			points = places
			queue_redraw()

## Every map of a walk asks for pictures with a number of its own.
static var _maps := 0

var _terrain := {"names": []}
var _houses: PackedVector2Array = []
## Nothing on the ground of Summa.
var _picture: IsthmusPicture
## The names on the picture, each with the `box` that it is written in, and the part that they are for.
var _named: Array[Dictionary] = []
var _named_for := Rect2()
var _number := _maps


func _init() -> void:
	_maps += 1
	add_to_group(MapColors.MAPS)
	clip_contents = true


## Shows the ground of the war that is drawn now. The walk makes the pictures of the Isthmus.
func begin(walk: IsthmusWalk) -> void:
	_picture = null if walk == null else IsthmusPicture.new(walk, _number)
	_named_for = Rect2()
	if walk == null:
		_terrain = WarSession.terrain()
		_houses = WarSession.house_places()
	shown = bounds()


func _process(_delta: float) -> void:
	if _picture == null or not is_visible_in_tree() or size.x < 1.0:
		return
	var view := Rect2(shown.position - Vector2(_corner().x, _corner().y) / _scale(), size / _scale())
	if _picture.shows(view, 1.0 / _scale()):
		queue_redraw()


func _draw() -> void:
	if _picture != null:
		_picture.draw_on(self, spot)
		_picture.draw_landmarks_on(self, spot, 1.0 / _scale(), points)
		_picture.draw_names_on(self, spot, 1.0 / _scale())
		_draw_scale()
		return
	draw_rect(Rect2(spot(Vector2(0.0, bounds().size.y)), bounds().size * _scale()), MapColors.of("woods"))
	for area: Dictionary in _terrain.areas:
		if area.ground == "village":
			draw_colored_polygon(_spots(area.corners), MapColors.of("village"))
	# Nothing hides anyone in front of a trench.
	for corners: PackedVector2Array in _terrain.cleared:
		draw_colored_polygon(_spots(corners), MapColors.of("open"))
	for area: Dictionary in _terrain.areas:
		if area.ground != "village":
			draw_colored_polygon(_spots(area.corners), MapColors.WATERS[2] if area.ground == "ice" else MapColors.of(area.ground))
	for hill: Dictionary in _terrain.hills:
		for part: float in [1.0, 0.65, 0.3]:
			draw_arc(spot(hill.top), hill.reach * part * _scale(), 0.0, TAU, 48, CONTOUR, 1.5, true)
	for river: PackedVector2Array in _terrain.rivers:
		draw_polyline(_spots(river), MapColors.of("river"), maxf(4.0, pixels(RIVER_WIDTH)), true)
	for road: PackedVector2Array in _terrain.roads:
		draw_polyline(_spots(road), MapColors.of("road"), maxf(3.0, pixels(ROAD_WIDTH)), true)
	_draw_houses()
	if _scale() < SHOWS_TREES:
		_draw_marks()
	else:
		_draw_trees()
	for trench: PackedVector2Array in _terrain.trenches:
		MapSigns.trench(self, _spots(trench), maxf(2.5, pixels(TRENCH_WIDTH)))
	for named: Dictionary in _terrain.names:
		if is_on_the_map(spot(named.at)):
			_draw_name(named.name, spot(named.at))
	_draw_scale()


## Shows more or less of the ground, and keeps the place under this spot where it is.
func zoom(by: float, at: Vector2) -> void:
	var whole := bounds().size
	var wide := clampf(shown.size.x * by, CLOSEST, whole.x)
	var part := (at - _corner()) / (shown.size * _scale())
	var fixed := shown.position + Vector2(part.x, 1.0 - part.y) * shown.size
	var its_size := whole * wide / whole.x
	_show(fixed - Vector2(part.x, 1.0 - part.y) * its_size, its_size)


## Moves the ground by so many pixels.
func drag(by: Vector2) -> void:
	_show(shown.position + Vector2(-by.x, by.y) / _scale(), shown.size)


## Moves the ground so that this place is in the middle, unless it is in sight already.
func brings_into_view(at: Vector2) -> void:
	if not _in_view().has_point(at):
		_show(at - shown.size / 2.0, shown.size)


func _show(corner: Vector2, its_size: Vector2) -> void:
	shown = Rect2(corner.clamp(bounds().position, bounds().end - its_size), its_size)


## Where a place on the ground is on this control.
func spot(at: Vector2) -> Vector2:
	return _corner() + Vector2(at.x - shown.position.x, shown.end.y - at.y) * _scale()


## The place on the ground under a spot on this control.
func place(at: Vector2) -> Vector2i:
	var from_corner := (at - _corner()) / _scale()
	return Vector2i(Vector2(shown.position.x + from_corner.x, shown.end.y - from_corner.y).round())


func is_on_the_map(at: Vector2) -> bool:
	return Rect2(Vector2.ZERO, size).has_point(at) and bounds().has_point(place(at))


## The ground that fits on this control, which is wider or higher than `shown` when it isn't square.
func _in_view() -> Rect2:
	var view := Rect2(shown.position - Vector2(_corner().x, _corner().y) / _scale(), size / _scale())
	return view.intersection(bounds())


## The stations and airfields on the map, each with the `spot` of its sign.
func landmarks() -> Array[Dictionary]:
	return [] if _picture == null else _picture.landmarks_on(self, spot, points)


func is_the_isthmus() -> bool:
	return _picture != null


## Where the names of places are written.
func name_boxes() -> Array[Rect2]:
	var boxes: Array[Rect2] = []
	if _picture != null:
		for written in _names_on_the_picture():
			boxes.append(written.box)
		return boxes
	for named: Dictionary in _terrain.names:
		boxes.append(_name_box(named.name, spot(named.at)))
	return boxes


## Whether the ground has a name written next to this place, such as Lähde by its road junction, or the same
## name a little further away.
func has_name_at(place: Vector2, called: String) -> bool:
	if _picture != null:
		return _names_on_the_picture().any(func(written: Dictionary) -> bool:
			var within := SAME_NAME_WITHIN if written.named.name == called else NAMED_WITHIN
			return place.distance_to(written.named.at) < within)
	return _terrain.names.any(func(named: Dictionary) -> bool: return place.distance_to(named.at) < NAMED_WITHIN)


func _names_on_the_picture() -> Array[Dictionary]:
	var now := Rect2(shown.position, size / _scale())
	if now != _named_for:
		_named_for = now
		_named = _picture.names_on(self, spot, 1.0 / _scale())
	return _named


## A length on the ground, in metres, in pixels.
func pixels(length: float) -> float:
	return length * _scale()


## What the map reaches over, in metres.
func bounds() -> Rect2:
	return WarSession.map_bounds()


func _scale() -> float:
	return minf(size.x / shown.size.x, size.y / shown.size.y)


func _corner() -> Vector2:
	return (size - shown.size * _scale()) / 2.0


func _spots(places: PackedVector2Array) -> PackedVector2Array:
	var spots: PackedVector2Array = []
	for at in places:
		spots.append(spot(at))
	return spots


## Signs for woods and swamps, closer together the closer one looks.
func _draw_marks() -> void:
	var apart := MARKS_APART
	while pixels(apart) > MARKS_NEED * 2.0:
		apart /= 2
	var view := _in_view()
	var first := Vector2i((view.position / apart).floor())
	var last := Vector2i((view.end / apart).ceil())
	for column in range(first.x, last.x):
		for row in range(first.y, last.y):
			var moved := Vector2(hash(Vector2i(column, row)) % 41, hash(Vector2i(row, column + 9)) % 41) / 100.0
			var at := (Vector2(column, row) + Vector2(0.3, 0.3) + moved) * apart
			var here := spot(at)
			match WarSession.ground_at(at):
				"woods":
					draw_colored_polygon([here + Vector2(0.0, -6.0), here + Vector2(4.0, 4.0), here + Vector2(-4.0, 4.0)], TREE)
				"swamp":
					draw_line(here - Vector2(6.0, 0.0), here + Vector2(6.0, 0.0), REED, 1.5)
					draw_line(here, here - Vector2(0.0, 5.0), REED, 1.5)


## Every tree where the platoons find it.
func _draw_trees() -> void:
	var view := _in_view()
	var first := Vector2i((view.position / SQUARE).floor()).max(Vector2i.ZERO)
	var last := Vector2i((view.end / SQUARE).ceil()).min(Vector2i(bounds().size) / SQUARE)
	for column in range(first.x, last.x):
		for row in range(first.y, last.y):
			for tree in WarSession.tree_places(Vector2i(column, row) * SQUARE, SQUARE):
				if view.has_point(tree):
					draw_circle(spot(tree), pixels(1.4), TREE)


func _draw_houses() -> void:
	for house in _houses:
		var its_size := (HOUSE_SIZE * _scale()).max(Vector2(5.0, 4.0))
		draw_rect(Rect2(spot(house) - its_size / 2.0, its_size), HOUSE)


func _draw_name(text: String, at: Vector2) -> void:
	var left := _name_box(text, at).position + Vector2(0.0, NAME_HEIGHT)
	draw_circle(at, 3.0, INK)
	draw_string_outline(get_theme_default_font(), left, text, HORIZONTAL_ALIGNMENT_LEFT, -1, NAME_HEIGHT, 6, MapColors.of("open"))
	draw_string(get_theme_default_font(), left, text, HORIZONTAL_ALIGNMENT_LEFT, -1, NAME_HEIGHT, INK)


## To the right of the place, or to the left if it would leave the map.
func _name_box(text: String, at: Vector2) -> Rect2:
	var wide := get_theme_default_font().get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, NAME_HEIGHT).x
	var box := Rect2(at + Vector2(8.0, -8.0 - NAME_HEIGHT), Vector2(wide, NAME_HEIGHT))
	if not is_on_the_map(box.end):
		box.position.x = at.x - 8.0 - wide
	return box


func _draw_scale() -> void:
	var length := LENGTHS[LENGTHS.find_custom(func(metres_long: int) -> bool: return metres_long <= shown.size.x / 4.0)]
	var corner := (_corner() + shown.size * _scale()).max(size if shown.size.x < bounds().size.x else Vector2.ZERO)
	var right := corner - Vector2(20.0, 20.0)
	var left := right - Vector2(pixels(length), 0.0)
	draw_line(left, right, INK, 3.0)
	var text := "%d km" % (length / 1000) if length >= 1000 else "%d m" % length
	draw_string_outline(get_theme_default_font(), left - Vector2(20.0, 8.0), text, HORIZONTAL_ALIGNMENT_CENTER, right.x - left.x + 40.0, 15, 5, MapColors.of("open"))
	draw_string(get_theme_default_font(), left - Vector2(20.0, 8.0), text, HORIZONTAL_ALIGNMENT_CENTER, right.x - left.x + 40.0, 15, INK)
