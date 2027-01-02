class_name SupremeMap
extends ArmyMap
## The map of the Supreme Commander. It shows every corps and its lines as the last Reports have them, and a
## numbered ring around each place that an objective is about.

const RING := 15.0
const BADGE := 10.0

var _named: Array = []
var _chosen_objective := 0


## What the Supreme Commander knows, the names of the corps that the next objective is for, and the number of the
## objective that is being changed, or 0.
func shows_the_front(supreme: Dictionary, named: Array, objective: int) -> void:
	if named != _named or objective != _chosen_objective:
		_named = named.duplicate()
		_chosen_objective = objective
		queue_redraw()
	shows_the_army(supreme, "")


func _is_chosen(corps: Dictionary) -> bool:
	return corps.name in _named


func _draw() -> void:
	super()
	if _army.is_empty():
		return
	for objective: Dictionary in _army.objectives:
		if "to" in objective and not objective.is_called_off:
			_draw_a_ring(spot(Vector2(objective.to)), objective.id)


func _draw_a_ring(at: Vector2, number: int) -> void:
	var is_chosen := number == _chosen_objective
	draw_arc(at, RING, 0.0, TAU, 32, PAPER, 7.0, true)
	draw_arc(at, RING, 0.0, TAU, 32, CHOSEN if is_chosen else FINNISH, 3.5, true)
	var badge := at + Vector2(RING, -RING)
	draw_circle(badge, BADGE, PAPER)
	draw_circle(badge, BADGE - 1.5, CHOSEN if is_chosen else FINNISH)
	draw_string(get_theme_default_font(), badge + Vector2(-BADGE, 5.0), str(number), HORIZONTAL_ALIGNMENT_CENTER, 2.0 * BADGE, 13, INK if is_chosen else PAPER)
