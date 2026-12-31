class_name IsthmusMap
extends Control
## The map of the Isthmus around a place, with north at the top. The game draws the ground of it in the
## background, and names, the player and their way are written on top.

## The player clicked on this place on the map.
signal picked(at: Vector2)

## Woods, open ground, swamp, ice, villages, nothing, roads, rivers, railways, trenches and the border.
const INKS: Array[Color] = [
	Color(0.66, 0.74, 0.67), Color(0.93, 0.93, 0.89), Color(0.76, 0.75, 0.62), Color(0.7, 0.84, 0.94), Color(0.9, 0.78, 0.66),
	Color(0.12, 0.155, 0.215), Color(0.55, 0.4, 0.27), Color(0.42, 0.63, 0.8), Color(0.2, 0.2, 0.22), Color(0.08, 0.22, 0.5), Color(0.72, 0.16, 0.2),
]
const INK := Color(0.12, 0.15, 0.2)
const PAPER := Color(0.97, 0.97, 0.94)
const PLAYER := Color(0.8, 0.1, 0.1)
const WAY := Color(0.8, 0.1, 0.1, 0.75)
const NAME_INKS: Dictionary[String, Color] = {"place": INK, "water": Color(0.1, 0.32, 0.6), "swamp": Color(0.4, 0.36, 0.14)}
## In metres for each pixel.
const CLOSEST := 2.0
const FIRST := 60.0
const ZOOM_STEP := 1.25
## From how many metres for each pixel on names of size 1 and 0 are left out.
const LEAVES_OUT: Array[float] = [16.0, 70.0, INF]
const NAME_HEIGHTS: Array[int] = [14, 15, 19]
## So many pixels from its place.
const BESIDE := 7.0
## The picture reaches this far beyond what is shown, as part of it, so that the map can move at once.
const BEYOND := 0.2
const LENGTHS: Array[int] = [20000, 10000, 5000, 2000, 1000, 500, 200, 100]
const LONGEST_SCALE := 160.0
## An arrow key moves the map by so many pixels, and Enter picks the place in the middle.
const KEY_STEP := 40.0
const ARROWS: Dictionary[Key, Vector2] = {
	KEY_UP: Vector2.UP,
	KEY_DOWN: Vector2.DOWN,
	KEY_LEFT: Vector2.LEFT,
	KEY_RIGHT: Vector2.RIGHT,
}
## A click that moves less than this many pixels picks a place.
const HOLDS_STILL := 5.0

## The place on the ground in the middle, in metres from the south-western corner of the Isthmus.
var middle := Vector2.ZERO:
	set(at):
		middle = at.clamp(Vector2.ZERO, IsthmusWalk.size())
		queue_redraw()
## How many metres each pixel is.
var metres := FIRST:
	set(new_metres):
		metres = new_metres
		queue_redraw()
## Whether the mouse moves it, comes closer and picks places. Otherwise the player stays in the middle.
var can_be_moved := false:
	set(can):
		can_be_moved = can
		focus_mode = Control.FOCUS_ALL if can else Control.FOCUS_NONE

var _walk: IsthmusWalk
var _number: int
var _names: Array[Dictionary]
var _picture: ImageTexture
## What the picture shows, in metres.
var _pictured := Rect2()
## What was asked for last.
var _asked := Rect2()
var _asked_metres := 0.0
var _player := Vector2.ZERO
var _heading := 0.0
var _dragged := 0.0
## Whether the keys moved it last, so that the middle is marked.
var _aims := false


func _init(walk: IsthmusWalk, number: int, names: Array[Dictionary]) -> void:
	_walk = walk
	_number = number
	_names = names
	# The most important names are written first, and none on top of them.
	_names.sort_custom(func(one: Dictionary, other: Dictionary) -> bool: return one.size > other.size)
	clip_contents = true


## Begins with a place in the middle, before any key has moved it.
func begin_at(at: Vector2) -> void:
	middle = at
	_aims = false
	grab_focus()


func look_at(player: Vector2, heading: float) -> void:
	if not is_visible_in_tree():
		return
	_player = player
	_heading = heading
	if not can_be_moved:
		middle = player
	_ask_for_a_picture()
	_take_the_picture()
	queue_redraw()


## Where a place on the ground is on this control.
func spot(at: Vector2) -> Vector2:
	return size / 2.0 + Vector2(at.x - middle.x, middle.y - at.y) / metres


## The place on the ground under a spot on this control.
func place(at: Vector2) -> Vector2:
	var away := (at - size / 2.0) * metres
	return middle + Vector2(away.x, -away.y)


func _gui_input(event: InputEvent) -> void:
	if not can_be_moved:
		return
	var pressed := event as InputEventKey
	if pressed:
		if pressed.pressed:
			_press(pressed.keycode)
		return
	accept_event()
	_aims = false
	var moved := event as InputEventMouseMotion
	if moved and moved.button_mask & MOUSE_BUTTON_MASK_LEFT:
		_dragged += moved.relative.length()
		if _dragged >= HOLDS_STILL:
			middle += Vector2(-moved.relative.x, moved.relative.y) * metres
	var click := event as InputEventMouseButton
	if click == null:
		return
	match click.button_index:
		MOUSE_BUTTON_LEFT when click.pressed:
			_dragged = 0.0
		MOUSE_BUTTON_LEFT when _dragged < HOLDS_STILL:
			picked.emit(place(click.position).clamp(Vector2.ZERO, IsthmusWalk.size()))
		MOUSE_BUTTON_WHEEL_UP when click.pressed:
			_zoom(1.0 / ZOOM_STEP, click.position)
		MOUSE_BUTTON_WHEEL_DOWN when click.pressed:
			_zoom(ZOOM_STEP, click.position)


func _press(key: Key) -> void:
	if key in ARROWS:
		_aims = true
		middle = place(size / 2.0 + ARROWS[key] * KEY_STEP)
	elif key == KEY_PAGEUP:
		_zoom(1.0 / ZOOM_STEP, size / 2.0)
	elif key == KEY_PAGEDOWN:
		_zoom(ZOOM_STEP, size / 2.0)
	elif key in [KEY_ENTER, KEY_KP_ENTER] and _aims:
		picked.emit(middle)
	else:
		return
	accept_event()


## Keeps the place under the mouse where it is.
func _zoom(by: float, at: Vector2) -> void:
	var fixed := place(at)
	var whole := Vector2(IsthmusWalk.size()) / size
	metres = clampf(metres * by, CLOSEST, maxf(whole.x, whole.y))
	middle += fixed - place(at)


func _shown() -> Rect2:
	return Rect2(middle - size * metres / 2.0, size * metres)


func _ask_for_a_picture() -> void:
	var shown := _shown()
	if _asked_metres == metres and _asked.encloses(shown):
		return
	_asked = shown.grow_individual(shown.size.x * BEYOND, shown.size.y * BEYOND, shown.size.x * BEYOND, shown.size.y * BEYOND)
	_asked_metres = metres
	var pixels := Vector2i((_asked.size / metres).ceil())
	_asked.size = Vector2(pixels) * metres
	_walk.ask_for_a_map(_number, _asked.position, metres, pixels, PackedColorArray(INKS))


func _take_the_picture() -> void:
	var made := _walk.next_map(_number)
	if made.is_empty():
		return
	var pixels: Vector2i = made.size
	_picture = ImageTexture.create_from_image(Image.create_from_data(pixels.x, pixels.y, false, Image.FORMAT_RGB8, made.picture))
	_pictured = Rect2(made.from, Vector2(pixels) * made.metres)


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), INKS[5])
	if _picture != null:
		var corner := spot(Vector2(_pictured.position.x, _pictured.end.y))
		draw_texture_rect(_picture, Rect2(corner, _pictured.size / metres), false)
	var way: PackedVector2Array = [spot(_player)]
	for at in _walk.way():
		way.append(spot(at))
	if way.size() > 1:
		draw_polyline(way, WAY, 3.0, true)
		draw_circle(way[-1], 6.0, WAY)
	_draw_names()
	_draw_player()
	_draw_scale()
	if _aims:
		_draw_the_aim()


func _draw_names() -> void:
	var font := get_theme_default_font()
	var written: Array[Rect2] = []
	var view := Rect2(Vector2.ZERO, size)
	for named in _names:
		var at := spot(named.at)
		if metres > LEAVES_OUT[named.size] or not view.has_point(at):
			continue
		var high := NAME_HEIGHTS[named.size]
		var wide := font.get_string_size(named.name, HORIZONTAL_ALIGNMENT_LEFT, -1, high).x
		var is_a_place: bool = named.kind == "place"
		var box := _name_box(at, Vector2(wide, high), is_a_place)
		if written.any(func(other: Rect2) -> bool: return other.intersects(box)):
			continue
		written.append(box)
		if is_a_place:
			draw_circle(at, 3.0, INK)
		var left := box.position + Vector2(0.0, high * 0.9)
		draw_string_outline(font, left, named.name, HORIZONTAL_ALIGNMENT_LEFT, -1, high, 5, Color(PAPER, 0.8))
		draw_string(font, left, named.name, HORIZONTAL_ALIGNMENT_LEFT, -1, high, NAME_INKS[named.kind])


## To the right of a place, or to the left if it would leave the map there. Other names are written on what they name.
func _name_box(at: Vector2, long: Vector2, is_a_place: bool) -> Rect2:
	var corner := at - long / 2.0
	if is_a_place:
		var is_left := at.x + BESIDE + long.x > size.x
		corner = at + Vector2(-BESIDE - long.x if is_left else BESIDE, -long.y * 0.6)
	return Rect2(corner.clamp(Vector2.ZERO, size - long), long)


func _draw_the_aim() -> void:
	var at := size / 2.0
	for line: Array in [[PAPER, 6.0], [INK, 2.0]]:
		draw_arc(at, 12.0, 0.0, TAU, 32, line[0], line[1], true)
		for way: Vector2 in ARROWS.values():
			draw_line(at + way * 6.0, at + way * 20.0, line[0], line[1])


## An arrow that points where the player looks.
func _draw_player() -> void:
	var ahead := Vector2(sin(_heading), cos(_heading))
	var right := ahead.orthogonal()
	var at := spot(_player)
	var arrow: PackedVector2Array = [at + ahead * 11.0, at - ahead * 7.0 + right * 7.0, at - ahead * 3.0, at - ahead * 7.0 - right * 7.0]
	draw_colored_polygon(arrow, PLAYER)
	arrow.append(arrow[0])
	draw_polyline(arrow, PAPER, 1.5, true)


func _draw_scale() -> void:
	var length := LENGTHS[LENGTHS.find_custom(func(long: int) -> bool: return long / metres <= minf(LONGEST_SCALE, size.x / 3.0))]
	var right := size - Vector2(14.0, 14.0)
	var left := right - Vector2(length / metres, 0.0)
	draw_line(left, right, PAPER, 6.0)
	draw_line(left, right, INK, 3.0)
	var text := "%d km" % (length / 1000) if length >= 1000 else "%d m" % length
	var font := get_theme_default_font()
	draw_string_outline(font, left - Vector2(20.0, 7.0), text, HORIZONTAL_ALIGNMENT_CENTER, right.x - left.x + 40.0, 14, 5, PAPER)
	draw_string(font, left - Vector2(20.0, 7.0), text, HORIZONTAL_ALIGNMENT_CENTER, right.x - left.x + 40.0, 14, INK)
