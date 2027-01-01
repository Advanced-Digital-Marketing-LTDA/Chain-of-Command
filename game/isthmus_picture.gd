class_name IsthmusPicture
extends RefCounted
## A picture of a part of the Isthmus from above, with north at the top, for one map. The game draws it in the
## background, and the names of places are written on top.

## Woods, open ground, swamp, villages, nothing, roads, paved roads, the dark and the light parts of railways
## and of the edges of paved roads, rivers, trenches and the border.
const INKS: Array[Color] = [
	Color(0.66, 0.74, 0.67), Color(0.93, 0.93, 0.89), Color(0.76, 0.75, 0.62), Color(0.9, 0.78, 0.66),
	Color(0.12, 0.155, 0.215), Color(0.55, 0.4, 0.27), Color(0.98, 0.6, 0.2),
	Color(0.16, 0.15, 0.16), Color(1.0, 1.0, 1.0), Color(0.42, 0.63, 0.8), Color(0.08, 0.22, 0.5), Color(0.72, 0.16, 0.2),
]
## Water that is open, that bears men and that bears tanks.
const ICE: Array[Color] = [Color(0.3, 0.5, 0.72), Color(0.5, 0.71, 0.89), Color(0.72, 0.86, 0.97)]
const INK := Color(0.12, 0.15, 0.2)
const PAPER := Color(0.97, 0.97, 0.94)
const NAME_INKS: Dictionary[String, Color] = {"place": INK, "water": Color(0.1, 0.32, 0.6), "swamp": Color(0.4, 0.36, 0.14)}
## From how many metres for each pixel on names of size 1 and 0 are left out.
const LEAVES_OUT: Array[float] = [16.0, 70.0, INF]
const NAME_HEIGHTS: Array[int] = [14, 15, 19]
## So many pixels from its place.
const BESIDE := 7.0
## The picture reaches this far beyond what is shown, as part of it, so that the map can move at once.
const BEYOND := 0.2

## Stations and airfields are smaller from further away than this, in metres for each pixel.
const FULL_SIZE := 45.0
const SMALLEST := 0.6
## A station stands this far beside a Strategic Point that is at the same place.
const SAME_PLACE := 400.0
const BESIDE_A_POINT := Vector2(-28.0, 4.0)

## All but the Arctic Ocean bear tanks.
const FROZEN: PackedColorArray = [ICE[2], ICE[2], ICE[2], ICE[0]]
## How the lakes, the rivers with a current, the sea and the Arctic Ocean are drawn on every map.
static var waters := FROZEN

## What the picture shows, in metres from the south-western corner of the Isthmus.
var pictured := Rect2()
## What was asked for last.
var asked := Rect2()

var _walk: IsthmusWalk
var _number: int
var _asked_metres := 0.0
var _asked_waters: PackedColorArray = []
var _picture: ImageTexture
## The most important ones first.
var _names := IsthmusWalk.names()
var _landmarks := IsthmusWalk.landmarks()


## Every map of a walk has its own number.
func _init(walk: IsthmusWalk, number: int) -> void:
	_walk = walk
	_number = number
	_names.sort_custom(func(one: Dictionary, other: Dictionary) -> bool: return one.size > other.size)


## Asks for a picture of this part, with so many metres for each pixel, unless the last one has it. Returns
## whether a new one has come.
func shows(part: Rect2, metres: float) -> bool:
	if _asked_metres != metres or _asked_waters != waters or not asked.encloses(part):
		asked = part.grow_individual(part.size.x * BEYOND, part.size.y * BEYOND, part.size.x * BEYOND, part.size.y * BEYOND)
		_asked_metres = metres
		_asked_waters = waters
		var pixels := Vector2i((asked.size / metres).ceil())
		asked.size = Vector2(pixels) * metres
		_walk.ask_for_a_map(_number, asked.position, metres, pixels, PackedColorArray(INKS), waters)
	var made := _walk.next_map(_number)
	if made.is_empty():
		return false
	var its_size: Vector2i = made.size
	_picture = ImageTexture.create_from_image(Image.create_from_data(its_size.x, its_size.y, false, Image.FORMAT_RGB8, made.picture))
	pictured = Rect2(made.from, Vector2(its_size) * made.metres)
	return true


## From now on the maps show this ice, as `WarSession.ice()` describes it.
static func freeze(ice: Array[Dictionary]) -> void:
	waters = PackedColorArray(ice.map(func(water: Dictionary) -> Color: return ICE[water.bears]))


## Draws it on a map. `spot` says where a place on the ground is there.
func draw_on(map: Control, spot: Callable) -> void:
	map.draw_rect(Rect2(Vector2.ZERO, map.size), INKS[4])
	if _picture != null:
		var corner: Vector2 = spot.call(Vector2(pictured.position.x, pictured.end.y))
		var far: Vector2 = spot.call(Vector2(pictured.end.x, pictured.position.y))
		map.draw_texture_rect(_picture, Rect2(corner, far - corner), false)


## Draws the stations and airfields. `points` are the Strategic Points that have signs of their own.
func draw_landmarks_on(map: Control, spot: Callable, metres: float, points: Array[Vector2] = []) -> void:
	var times := clampf(FULL_SIZE / metres, SMALLEST, 1.0)
	for landmark in landmarks_on(map, spot, points):
		map.draw_set_transform(landmark.spot, 0.0, Vector2.ONE * times)
		if landmark.kind == "station":
			MapSigns.station(map, Vector2.ZERO)
		else:
			MapSigns.airfield(map, Vector2.ZERO, landmark.side)
	map.draw_set_transform(Vector2.ZERO)


## Those that are on the map, each with the `spot` that its sign is drawn on.
func landmarks_on(map: Control, spot: Callable, points: Array[Vector2] = []) -> Array[Dictionary]:
	var shown: Array[Dictionary] = []
	for landmark in _landmarks:
		var at: Vector2 = landmark.at
		var is_taken := points.any(func(point: Vector2) -> bool: return point.distance_to(at) < SAME_PLACE)
		var its: Vector2 = spot.call(at) + (BESIDE_A_POINT if is_taken else Vector2.ZERO)
		if Rect2(Vector2.ZERO, map.size).has_point(its):
			shown.append(landmark.merged({"spot": its}))
	return shown


func draw_names_on(map: Control, spot: Callable, metres: float) -> void:
	var font := map.get_theme_default_font()
	for written in names_on(map, spot, metres):
		var named: Dictionary = written.named
		var box: Rect2 = written.box
		var high := NAME_HEIGHTS[named.size]
		if named.kind == "place":
			map.draw_circle(spot.call(named.at), 3.0, INK)
		var left := box.position + Vector2(0.0, high * 0.9)
		map.draw_string_outline(font, left, named.name, HORIZONTAL_ALIGNMENT_LEFT, -1, high, 5, Color(PAPER, 0.8))
		map.draw_string(font, left, named.name, HORIZONTAL_ALIGNMENT_LEFT, -1, high, NAME_INKS[named.kind])


## The names that have room on a map, each with the box that it is written in. The most important ones come
## first, and none is written on top of them.
func names_on(map: Control, spot: Callable, metres: float) -> Array[Dictionary]:
	var font := map.get_theme_default_font()
	var written: Array[Dictionary] = []
	var view := Rect2(Vector2.ZERO, map.size)
	for named in _names:
		if metres > LEAVES_OUT[named.size]:
			continue
		var at: Vector2 = spot.call(named.at)
		if not view.has_point(at):
			continue
		var high := NAME_HEIGHTS[named.size]
		var wide := font.get_string_size(named.name, HORIZONTAL_ALIGNMENT_LEFT, -1, high).x
		var box := _name_box(at, Vector2(wide, high), named.kind == "place", map.size)
		if not written.any(func(other: Dictionary) -> bool: return box.intersects(other.box)):
			written.append({"named": named, "box": box})
	return written


## To the right of a place, or to the left if it would leave the map there. Other names are written on what they name.
func _name_box(at: Vector2, long: Vector2, is_a_place: bool, room: Vector2) -> Rect2:
	var corner := at - long / 2.0
	if is_a_place:
		var is_left := at.x + BESIDE + long.x > room.x
		corner = at + Vector2(-BESIDE - long.x if is_left else BESIDE, -long.y * 0.6)
	return Rect2(corner.clamp(Vector2.ZERO, room - long), long)
