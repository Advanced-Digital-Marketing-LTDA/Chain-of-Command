class_name ArmyMap
extends CorpsMap
## The map of the General of the Army. It shows every corps and its lines only as the last Reports have them,
## and the divisions that are straight under the army.

var _army := {}
var _chosen_corps := ""


## What the army knows, and the name of the corps that Orders go to.
func shows_the_army(army: Dictionary, chosen: String) -> void:
	var is_new := army != _army or chosen != _chosen_corps
	_army = army
	_chosen_corps = chosen
	# It has no size before it is laid out for the first time.
	var has_a_new_picture := size >= Vector2.ONE and _picture.shows(_shown(), metres)
	if is_new or has_a_new_picture:
		queue_redraw()


func _is_chosen(corps: Dictionary) -> bool:
	return corps.name == _chosen_corps


## The name of the corps whose sign is at this place, or nothing.
func corps_at(at: Vector2) -> String:
	for corps: Dictionary in _army.corps:
		if corps.reports and corps.reports[-1].at and _sign_of(corps).has_point(spot(at)):
			return corps.name
	return ""


func _draw() -> void:
	_picture.draw_on(self, spot)
	if _army.is_empty():
		return
	for corps: Dictionary in _army.corps:
		_draw_lines_of(corps)
	var reserve: Array = _army.divisions.filter(func(division: Dictionary) -> bool: return division.corps.is_empty())
	for division: Dictionary in reserve:
		_draw_a_course(division.course, false, true, division.line)
	var points: Array[Vector2] = []
	points.assign(_army.points.map(func(point: Dictionary) -> Vector2: return point.at))
	_picture.draw_landmarks_on(self, spot, metres, points)
	_picture.draw_names_on(self, spot, metres)
	_draw_points(_army.points)
	_draw_the_enemy()
	var signs: Array[Rect2] = []
	for division: Dictionary in reserve:
		if division.course.size() > 0:
			var at: Vector2 = division.course[division.course.size() / 2]
			signs.append(Rect2(spot(at) - DIVISION / 2.0, DIVISION))
			_draw_sign(signs[-1], "XX", division.name.trim_suffix(" Division"), false, false)
	for corps: Dictionary in _army.corps:
		if corps.reports and corps.reports[-1].at:
			_draw_corps(corps)
			signs.append(_sign_of(corps))
	_write_the_names_of_lines(signs)
	_draw_scale()
	if _signs.button_pressed:
		_draw_key()
	if _aims:
		_draw_the_aim()


## Each division of the corps holds its own part of the line that the corps wrote of last.
func _draw_lines_of(corps: Dictionary) -> void:
	var held: String = corps.reports[-1].line if corps.reports else ""
	for line: Dictionary in corps.lines:
		for part: int in line.courses.size():
			_draw_a_course(line.courses[part], _is_chosen(corps), line.name == held, line.names[part])


func _draw_a_course(course: PackedVector2Array, is_chosen: bool, is_held: bool, title: String) -> void:
	var drawn := PackedVector2Array()
	for at in course:
		drawn.append(spot(at))
	if drawn.size() > 1:
		_draw_line(drawn, is_chosen, is_held, title)


## Whether the Finns hold this Strategic Point, as far as the last Reports say.
func is_finnish(point: Dictionary) -> bool:
	for corps: Dictionary in _army.corps:
		if corps.reports:
			var last: Dictionary = corps.reports[-1]
			if point.at in last.lost or point.at in last.taken:
				return not point.is_finnish
	return point.is_finnish


func _enemy_sizes() -> Array[String]:
	return ["platoon", "company", "battalion", "regiment", "division", "corps"]


func _every_point() -> Array:
	return _army.points if _army else []


func _draw_corps(corps: Dictionary) -> void:
	var box := _sign_of(corps)
	_draw_sign(box, "XXX", corps.name.trim_suffix(" Corps"), _is_chosen(corps), WarText.is_trouble(corps.reports[-1]))
	if corps.name == _army.main_effort:
		_write_by(box, box.size.y + 17.0, "Main effort")
