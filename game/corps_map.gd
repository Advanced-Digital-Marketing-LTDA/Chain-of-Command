class_name CorpsMap
extends IsthmusMap
## The map of a Corps General. It shows the divisions, their lines and the Strategic Points only as the
## last Reports have them.

const FINNISH := Color(0.08, 0.22, 0.5)
const SOVIET := Color(0.55, 0.05, 0.05)
const CHOSEN := Color(1.0, 0.76, 0.2)
const DIVISION := Vector2(44.0, 28.0)
const TITLE := 15
const BESIDE_A_TITLE := 8.0
## What stands above the sign of whoever has up to so many companies.
const SIZES: Array[Array] = [[3, "II"], [9, "III"], [INF, "XX"]]
const KINDS: Array[String] = ["Division", "Detachment", "Separate Battalion", "Infantry Regiment", "Brigade"]
## The names of major Strategic Points are written from this close, in metres for each pixel.
const NAMES_POINTS := 100.0
const LINE_WIDTH := 5.0
## The map shows this much around the lines that are held when it opens, in metres.
const AROUND := 28000.0
const TROUBLE := 10.0

## Opens the list that explains the signs.
var _signs := MapSigns.button(queue_redraw)
var _corps := {}
var _chosen := -1
## Units as `WarSession.enemy_units()` describes them, the large ones last.
var _enemies: Array[Dictionary] = []
var _now := 0
## The lines that have been drawn and still need their names: the course on the screen, and the name.
var _names: Array[Array] = []


func _init(walk: IsthmusWalk, number: int) -> void:
	super(walk, number)
	add_child(_signs)
	_signs.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_LEFT, Control.PRESET_MODE_MINSIZE, int(MapSigns.GAP))
	_signs.grow_vertical = Control.GROW_DIRECTION_BEGIN


## What the corps knows, and the number of the division that Orders go to.
func shows_the_corps(corps: Dictionary, chosen: int) -> void:
	var is_new := corps != _corps or chosen != _chosen
	_corps = corps
	_chosen = chosen
	# It has no size before it is laid out for the first time.
	var has_a_new_picture := size >= Vector2.ONE and _picture.shows(_shown(), metres)
	if is_new or has_a_new_picture:
		queue_redraw()


func shows_the_enemy(units: Array[Dictionary], now: int) -> void:
	var sorted := MapSigns.by_size(units)
	# Signs fade too slowly to draw them more than once a minute.
	if sorted != _enemies or now / 60 != _now / 60:
		_enemies = sorted
		_now = now
		queue_redraw()


func _draw_the_enemy() -> void:
	for unit in _enemies:
		MapSigns.enemy_unit(self, spot(Vector2(unit.at)), unit.reach / metres, unit, MapSigns.left_of(unit, _now))


## Shows all of these places in a room of this size on the screen.
func looks_at(places: PackedVector2Array, room: Vector2) -> void:
	var around := Rect2(places[0], Vector2.ZERO)
	for place in places:
		around = around.expand(place)
	around = around.grow(AROUND)
	middle = around.get_center()
	metres = maxf(around.size.x / room.x, around.size.y / room.y)


## The number of the division whose sign is at this place, or -1.
func division_at(at: Vector2) -> int:
	for division: Dictionary in _corps.divisions:
		if division.reports and division.reports[-1].at and _sign_of(division).has_point(spot(at)):
			return division.number
	return -1


func _sign_of(division: Dictionary) -> Rect2:
	var wide := get_theme_default_font().get_string_size(_title_of(division), HORIZONTAL_ALIGNMENT_LEFT, -1, TITLE).x
	var extent := Vector2(maxf(DIVISION.x, wide + 2.0 * BESIDE_A_TITLE), DIVISION.y)
	return Rect2(spot(Vector2(division.reports[-1].at[0])) - extent / 2.0, extent)


## The name without what kind of unit it is, which stands above the sign.
func _title_of(division: Dictionary) -> String:
	var title: String = division.name
	for kind in KINDS:
		title = title.replace(kind, "")
	return title.strip_edges()


func _draw() -> void:
	_picture.draw_on(self, spot)
	if _corps.is_empty():
		return
	for division: Dictionary in _corps.divisions:
		_draw_lines(division)
	var points: Array[Vector2] = []
	points.assign(_corps.points.map(func(point: Dictionary) -> Vector2: return point.at))
	_picture.draw_landmarks_on(self, spot, metres, points)
	_picture.draw_names_on(self, spot, metres)
	_draw_points(_corps.points)
	_draw_the_enemy()
	var signs: Array[Rect2] = []
	for division: Dictionary in _corps.divisions:
		if division.reports and division.reports[-1].at:
			_draw_division(division)
			signs.append(_sign_of(division))
	_write_the_names_of_lines(signs)
	_draw_scale()
	if _signs.button_pressed:
		_draw_key()
	if _aims:
		_draw_the_aim()


func _key_lines() -> Array[Dictionary]:
	var lines := MapSigns.lines_of_the_ground(self)
	lines.append(MapSigns.line("Line to go to", func(at: Vector2) -> void: _draw_line([at - Vector2(17.0, 0.0), at + Vector2(17.0, 0.0)], true, false)))
	lines.append(MapSigns.line("Line that is held", func(at: Vector2) -> void: draw_line(at - Vector2(17.0, 0.0), at + Vector2(17.0, 0.0), FINNISH, LINE_WIDTH)))
	lines.append_array(MapSigns.lines_of_the_points(func(at: Vector2, is_ours: bool, is_major: bool) -> void: MapSigns.strategic_point(self, at, is_ours, is_major)))
	lines.append_array(MapSigns.lines_of_the_enemy(self, _enemy_sizes()))
	for flight: Array in Flights.SIGNS:
		lines.append(Flights.line(self, flight))
	lines.append(Flights.line_of_ships(self))
	return lines


## The units that its general thinks in, and the signs of whoever hasn't added up to them yet.
func _enemy_sizes() -> Array[String]:
	return ["platoon", "company", "battalion", "regiment", "division"]


## What the list that explains the signs covers, if it is open.
func key() -> Rect2:
	if not _signs.button_pressed:
		return Rect2()
	var extent := MapSigns.key_size(_key_lines().size(), _signs.position.y - MapSigns.GAP * 2.0)
	return Rect2(Vector2(MapSigns.GAP, _signs.position.y - extent.y - MapSigns.GAP), extent)


func _draw_key() -> void:
	MapSigns.draw_key(self, key(), _key_lines())


## The line that the division wrote of last is thick, and the others that it can hold are thin.
func _draw_lines(division: Dictionary) -> void:
	for line: Dictionary in division.lines:
		var course := PackedVector2Array()
		for at: Vector2 in line.course:
			course.append(spot(at))
		if course.size() < 2:
			continue
		var is_held: bool = division.reports and division.reports[-1].line == line.name
		_draw_line(course, division.number == _chosen, is_held, line.name)


## A line on the screen with its name along it, of whoever has been chosen or of someone else. Nobody else's is
## drawn if it isn't held.
func _draw_line(course: PackedVector2Array, is_chosen: bool, is_held: bool, title := "") -> void:
	if is_held:
		draw_polyline(course, INK if is_chosen else PAPER, LINE_WIDTH + 3.0, true)
		draw_polyline(course, CHOSEN if is_chosen else FINNISH, LINE_WIDTH, true)
	elif is_chosen:
		draw_polyline(course, PAPER, 5.0, true)
		draw_polyline(course, FINNISH, 2.5, true)
	# A division that has no line of its own there is drawn at the same one twice.
	if title and (is_held or is_chosen) and [course, title] not in _names:
		_names.append([course, title])


## The names come on top of everything else on the map.
func _write_the_names_of_lines(signs: Array[Rect2]) -> void:
	for its: Array in _names:
		MapSigns.name_along(self, its[0], its[1], signs)
	_names.clear()


## Whether the corps holds this Strategic Point, as far as the last Reports say.
func is_finnish(point: Dictionary) -> bool:
	for division: Dictionary in _corps.divisions:
		if division.reports:
			var last: Dictionary = division.reports[-1]
			if point.at in last.lost or point.at in last.taken:
				return not point.is_finnish
	return point.is_finnish


## The major ones come on top, with their names.
func _draw_points(points: Array) -> void:
	for is_major: bool in [false, true]:
		for point: Dictionary in points:
			if point.is_major == is_major:
				MapSigns.strategic_point(self, spot(Vector2(point.at)), is_finnish(point), is_major)
	if metres > NAMES_POINTS:
		return
	for point: Dictionary in points:
		if point.is_major:
			var around := Rect2(spot(Vector2(point.at)), Vector2.ZERO).grow(MapSigns.MAJOR_POINT)
			_write_by(around, around.size.y + 13.0, point.name)


func _every_point() -> Array:
	return _corps.points if _corps else []


func _get_tooltip(at: Vector2) -> String:
	var unit := MapSigns.enemy_unit_at(_enemies, at, spot)
	if unit:
		return WarText.enemy_unit(unit)
	for is_major: bool in [true, false]:
		for point: Dictionary in _every_point():
			var reach := MapSigns.MAJOR_POINT if is_major else MapSigns.MINOR_POINT
			if point.is_major == is_major and spot(Vector2(point.at)).distance_to(at) <= reach:
				var holder := "The Finns" if is_finnish(point) else "The Soviets"
				return "%s, %s. %s hold it, as far as the Reports say." % [point.name, MapSigns.kind_of_point(point), holder]
	return ""


## The sign of a division is a box with two crosses above it, and smaller units have bars. A red dot with a !
## means that its last word was of trouble.
func _draw_division(division: Dictionary) -> void:
	var how_large: String = "X" if division.name.begins_with("Brigade") else SIZES[SIZES.find_custom(func(one: Array) -> bool: return division.companies <= one[0])][1]
	_draw_sign(_sign_of(division), how_large, _title_of(division), division.number == _chosen, WarText.is_trouble(division.reports[-1]))


func _draw_sign(box: Rect2, size_of_it: String, title: String, is_chosen: bool, is_in_trouble: bool) -> void:
	draw_rect(box.grow(3.0), PAPER)
	draw_rect(box, CHOSEN if is_chosen else PAPER)
	draw_rect(box, FINNISH, false, 2.0)
	_write_by(box, -5.0, size_of_it)
	var font := get_theme_default_font()
	draw_string(font, box.position + Vector2(0.0, 20.0), title, HORIZONTAL_ALIGNMENT_CENTER, box.size.x, TITLE, INK)
	if is_in_trouble:
		var corner := Vector2(box.end.x, box.position.y)
		draw_circle(corner, TROUBLE, PAPER)
		draw_circle(corner, TROUBLE - 2.0, SOVIET)
		draw_string(font, corner + Vector2(-TROUBLE, 5.0), "!", HORIZONTAL_ALIGNMENT_CENTER, 2.0 * TROUBLE, 14, PAPER)


## A word above or below a sign, this far from its upper edge.
func _write_by(box: Rect2, below: float, word: String) -> void:
	var font := get_theme_default_font()
	var wide := font.get_string_size(word, HORIZONTAL_ALIGNMENT_LEFT, -1, 14).x
	var at := Vector2(box.get_center().x - wide / 2.0, box.position.y + below)
	draw_string_outline(font, at, word, HORIZONTAL_ALIGNMENT_LEFT, -1, 14, 5, PAPER)
	draw_string(font, at, word, HORIZONTAL_ALIGNMENT_LEFT, -1, 14, FINNISH)
