class_name MarkedPlace
extends Control
## A ring on top of a map, around the place that the player has just chosen in a list.

const REACH := 22.0
const COLOR := Color(0.96, 0.78, 0.3)

## The map, which can say where a `spot` is and has `brings_into_view`.
var _map: Control
var _at := Vector2.ZERO


func _init(map: Control) -> void:
	_map = map
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	clip_contents = true
	set_anchors_preset(Control.PRESET_FULL_RECT)
	map.draw.connect(queue_redraw)
	map.add_child(self)
	hide()


## The map moves only if the place is out of sight.
func mark(at: Vector2i) -> void:
	_at = at
	show()
	_map.brings_into_view(_at)
	queue_redraw()


func _draw() -> void:
	var at: Vector2 = _map.spot(_at)
	draw_arc(at, REACH, 0.0, TAU, 40, MapSigns.PAPER, 7.0, true)
	draw_arc(at, REACH, 0.0, TAU, 40, COLOR, 3.5, true)
