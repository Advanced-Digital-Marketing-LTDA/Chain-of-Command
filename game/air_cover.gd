class_name AirCover
extends Control
## The ground where the fighters of a corps are before Soviet bombers, on top of a map. It shows while the player
## chooses what they should guard, with a ring around the place.

const SHADE := Color(0.2, 0.45, 0.85, 0.28)
const EDGE := Color(0.08, 0.22, 0.5)
const SIZE := 15
const CORNERS := 64
const AROUND_THE_TEXT := Vector2(6.0, 3.0)

## The map, which can say where a `spot` is and which `place` is under one.
var _map: Control
var _covers: Array[Dictionary] = []
var _guards_within := 0.0
## What the fighters should guard, or nothing as long as the ring follows the mouse.
var _at: Variant


func _init(map: Control) -> void:
	_map = map
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	clip_contents = true
	set_anchors_preset(Control.PRESET_FULL_RECT)
	map.draw.connect(queue_redraw)
	map.add_child(self)
	hide()


## `at` is the place that the player has chosen, or null before that.
func show_covers(war: WarSession, at: Variant) -> void:
	var covers := war.air_covers()
	if covers != _covers or at != _at or not visible:
		queue_redraw()
	_covers = covers
	_at = at
	_guards_within = war.interceptors_guard_within()
	show()


func _process(_delta: float) -> void:
	if visible and _at == null:
		queue_redraw()


func _draw() -> void:
	var font := get_theme_default_font()
	for cover in _covers:
		var middle: Vector2 = _map.spot(cover.at)
		var edge := PackedVector2Array()
		for place: Vector2 in cover.edge:
			edge.append(_map.spot(place))
		for number in edge.size():
			var corner := PackedVector2Array([middle, edge[number], edge[(number + 1) % edge.size()]])
			# Three places in a row have nothing between them.
			if absf((corner[1] - middle).cross(corner[2] - middle)) > 1.0:
				draw_colored_polygon(corner, SHADE)
		if edge:
			edge.append(edge[0])
			draw_polyline(edge, MapSigns.PAPER, 5.0, true)
			draw_polyline(edge, EDGE, 2.5, true)
		var text := WarText.cover(cover)
		var room := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1.0, SIZE)
		var below := middle + Vector2(-room.x / 2.0, 40.0)
		draw_rect(Rect2(below - Vector2(0.0, font.get_ascent(SIZE)), room).grow_individual(AROUND_THE_TEXT.x, AROUND_THE_TEXT.y, AROUND_THE_TEXT.x, AROUND_THE_TEXT.y), MapSigns.PAPER)
		draw_string(font, below, text, HORIZONTAL_ALIGNMENT_LEFT, -1.0, SIZE, EDGE)
	var at: Vector2 = get_local_mouse_position() if _at == null else _map.spot(Vector2(_at))
	var ring := PackedVector2Array()
	var place: Vector2 = _map.place(at)
	for number in CORNERS + 1:
		ring.append(_map.spot(place + Vector2.from_angle(TAU * number / CORNERS) * _guards_within))
	draw_polyline(ring, MapSigns.PAPER, 5.0, true)
	draw_polyline(ring, SituationMap.CHOSEN, 2.5, true)
