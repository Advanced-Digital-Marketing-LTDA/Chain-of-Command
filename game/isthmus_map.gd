class_name IsthmusMap
extends Control
## The map of the Isthmus around a place, with north at the top. The game draws the ground of it in the
## background, and names, the player and their way are written on top.

## The player clicked on this place on the map.
signal picked(at: Vector2)

const INK := Color(0.12, 0.15, 0.2)
const PAPER := Color(0.97, 0.97, 0.94)
const PLAYER := Color(0.8, 0.1, 0.1)
const WAY := Color(0.8, 0.1, 0.1, 0.75)
## In metres for each pixel.
const CLOSEST := 2.0
const FIRST := 60.0
const ZOOM_STEP := 1.25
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
		var bounds := IsthmusWalk.bounds()
		middle = at.clamp(bounds.position, bounds.end)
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
var _picture: IsthmusPicture
var _player := Vector2.ZERO
var _heading := 0.0
var _dragged := 0.0
## Whether the keys moved it last, so that the middle is marked.
var _aims := false


func _init(walk: IsthmusWalk, number: int) -> void:
	_walk = walk
	_picture = IsthmusPicture.new(walk, number)
	clip_contents = true
	add_to_group(MapColors.MAPS)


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
	_picture.shows(_shown(), metres)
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
			picked.emit(IsthmusWalk.inside(place(click.position)))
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
		picked.emit(IsthmusWalk.inside(middle))
	else:
		return
	accept_event()


## Keeps the place under the mouse where it is.
## Moves the map so that this place is in the middle, unless it is in sight already.
func brings_into_view(at: Vector2) -> void:
	if not _shown().has_point(at):
		middle = at


func _zoom(by: float, at: Vector2) -> void:
	var fixed := place(at)
	var whole := IsthmusWalk.bounds().size / size
	metres = clampf(metres * by, CLOSEST, maxf(whole.x, whole.y))
	middle += fixed - place(at)


func _shown() -> Rect2:
	return Rect2(middle - size * metres / 2.0, size * metres)


func _draw() -> void:
	_picture.draw_on(self, spot)
	var way: PackedVector2Array = [spot(_player)]
	for at in _walk.way():
		way.append(spot(at))
	if way.size() > 1:
		draw_polyline(way, WAY, 3.0, true)
		draw_circle(way[-1], 6.0, WAY)
	_picture.draw_landmarks_on(self, spot, metres)
	_picture.draw_names_on(self, spot, metres)
	_draw_player()
	_draw_scale()
	if _aims:
		_draw_the_aim()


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
