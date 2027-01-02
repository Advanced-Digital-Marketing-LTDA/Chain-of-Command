class_name SituationMap
extends Control
## A map of the sector, or of a part of it. It shows only what the Reports say.

signal mark_pressed(mark: int)
signal place_pressed(place: Vector2i)

const FINNISH := Color(0.08, 0.22, 0.5)
const SOVIET := Color(0.55, 0.05, 0.05)
const PAPER := Color(0.97, 0.97, 0.94)
const INK := Color(0.12, 0.15, 0.2)
const CHOSEN := Color(1.0, 0.76, 0.2)
const FIRE := Color(0.75, 0.25, 0.0)
const BURNT := Color(0.3, 0.28, 0.27, 0.8)
const ORDERED := Color(0.75, 0.3, 0.0)
## The platoon is where it was ordered to be if it is this close, in metres.
const ORDERED_WITHIN := 200.0
const PLATOON := Vector2(26.0, 18.0)
## The size of a squad, and three of them that of a platoon.
const OWN_SIGN := "•"
## A platoon on the whole map. It grows to its full size as one looks closer, by its part of the front.
const PLATOON_AT_LEAST := Vector2(11.0, 9.0)
const FRONT := 110.0
## The sign of a company, battalion or regiment stands this far above its platoons.
const SIGN := Vector2(34.0, 20.0)
## On the whole map, unless the player has chosen it.
const SIGN_FROM_AFAR := Vector2(22.0, 13.0)
const SIGN_ABOVE := 24.0
const ENEMY := Vector2(24.0, 16.0)
## Every type of unit has its own military sign in a box, blue for the Finns and red for the Soviets.
const TYPES: Dictionary[String, String] = {
	"infantry": "Infantry", "tanks": "Tanks", "tank_gun": "Anti-tank gun", "artillery": "Artillery",
	"air_gun": "Anti-aircraft gun", "patrol": "Patrol", "leader": "Platoon Leader",
}
## The sign of a gun or a Patrol stands this far from its place.
const GUN := Vector2(-20.0, 38.0)
const AIR_GUN := Vector2(20.0, 20.0)
## Half of a line that explains itself in the list of signs.
const ASIDE := Vector2(17.0, 0.0)
const FORT := Vector2(34.0, 26.0)
const DEPOT := Vector2(-28.0, 36.0)
## What stations and airfields are called in words.
const LANDMARKS: Dictionary[String, String] = {"station": "a railway station", "airfield": "an airfield"}
## A sign without a box explains itself to a mouse this close.
const NEAR := 12.0
const DEPOT_SIZE := Vector2(30.0, 24.0)
## Room for an aircraft and what it does.
const AIRCRAFT := 31.0
const KEY_GAP := 8.0
const POINT := 18.0
## A click this close to a platoon or a sign chooses it.
const CLOSE_ENOUGH := 26.0
const SMALL := 14
## How long it takes a mark to fade as far as it does, in seconds, and how much is left of it then.
const UNIT_FADES := 7200.0
const ENEMY_FADES := 3600.0
## Metres between the edge of the map and whoever is closest to it.
const AROUND_THE_LAST := 60.0
const FADED := 0.4
## Black is easier to read than white on anything lighter than this.
const LIGHT := 0.179
## How far one press of an arrow key moves the target, in metres.
const STEP := 100.0
const ARROWS: Dictionary[Key, Vector2] = {
	KEY_UP: Vector2(0.0, STEP),
	KEY_DOWN: Vector2(0.0, -STEP),
	KEY_LEFT: Vector2(-STEP, 0.0),
	KEY_RIGHT: Vector2(STEP, 0.0),
}
const ZOOM_STEP := 1.25

## Whether the next click picks a place instead of a company. The arrow keys and Enter pick one too.
var picks_a_place := false:
	set(picks):
		picks_a_place = picks
		mouse_default_cursor_shape = Control.CURSOR_CROSS if picks else Control.CURSOR_ARROW
		focus_mode = Control.FOCUS_ALL if picks else Control.FOCUS_NONE
		if picks:
			grab_focus()
		queue_redraw()

## What the next click fires, `guns` or `fort`, so that the map shows how far it reaches.
var aims_with := "":
	set(with):
		if with != aims_with:
			aims_with = with
			queue_redraw()

## Whatever the player chooses among: a regiment, battalions, companies or platoons. Each has a `name`,
## the short `label` and `size` of its sign, its platoons and when that was written. It can have its men
## and losses, whether it is `chosen`, the `ways` its companies were sent and aren't at the end of yet,
## and the Order for a Patrol until it reports.
var _marks: Array[Dictionary] = []
## Strategic Points, with who held them at the last midnight.
var _points: Array[Dictionary] = []
var _enemies: Array[Dictionary] = []
## The units that the enemies add up to, as `WarSession.enemies_as()` describes them, the large ones last. Without
## any, everyone is drawn the way they were seen.
var _enemy_units: Array[Dictionary] = []
var _guns: Dictionary = {"missions": [], "positions": []}
## Where the trucks and the sleds of the division are on their way, and the depots that they come from.
var _trucks: Array[Vector2i] = []
var _sleds: Array[Vector2i] = []
var _depots: Array[Vector2i] = []
## Trains, repair crews and cuts, as `WarSession.railway_map()` has them.
var _railways: Dictionary = {}
## Pairs of places along the roads that trucks and sleds keep off.
var _cut_roads: Array[Vector2i] = []
var _closed_places: Array[Vector2i] = []
## The lines that a division can hold, as `WarSession.lines()` describes them.
var _lines: Array[Dictionary] = []
## Trenches that the Finns have dug, fires and bunkers that are being built, as `WarSession.fieldworks()`
## describes them.
var _fieldworks: Dictionary = {}
## The coastal forts, as `WarSession.forts()` describes them.
var _forts: Array[Dictionary] = []
## The Air Missions that are on their way, as `WarSession.air_answers()` describes them, and the Finnish
## anti-aircraft guns.
var _air_missions: Array[Dictionary] = []
var _air_guns: Array[Dictionary] = []
## Where the Finnish anti-tank guns are.
var _tank_guns: Array[Vector2i] = []
var _now := 0
var _ground: GroundMap
## The place that Enter picks.
var _target: Vector2
## Where the player's own platoon is, if they lead one.
var _own := Vector2.INF
## Where its Order wants it, and where it is marching to.
var _ordered_to := Vector2.INF
var _marches_to := Vector2.INF
## What the player leads, in words, and how close it has to be to where its Order wants it.
var own_name := "Your platoon"
var ordered_within := ORDERED_WITHIN
## Whether it is too small for the times of Reports.
var is_small := false:
	set(small):
		is_small = small
		_signs.visible = not small
## Opens what explains the signs, which hides the ground below it.
var _signs := MapSigns.button(queue_redraw)
## Where there is text already.
var _written: Array[Rect2] = []


func _init() -> void:
	clip_contents = true
	add_to_group(MapColors.MAPS)
	_ground = GroundMap.new()
	_ground.show_behind_parent = true
	_ground.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_ground)
	_ground.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(_signs)
	_signs.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_LEFT, Control.PRESET_MODE_MINSIZE, int(KEY_GAP))
	_signs.grow_vertical = Control.GROW_DIRECTION_BEGIN


## Shows the ground of the war that is drawn now. The walk makes the pictures of the Isthmus.
func begin(walk: IsthmusWalk) -> void:
	_ground.begin(walk)
	_target = _ground.bounds().get_center()
	queue_redraw()


## Marks the player's platoon, where its Order wants it and where it is marching to, if it is.
func show_platoon(at: Vector2, ordered_to: Vector2, marches_to: Array[Vector2i]) -> void:
	var goal := Vector2(marches_to[0]) if marches_to else Vector2.INF
	if at == _own and ordered_to == _ordered_to and goal == _marches_to:
		return
	_own = at
	_ordered_to = ordered_to
	_marches_to = goal
	queue_redraw()


## The mark of a company, as `WarSession.units()` describes it.
static func company(unit: int, known: Dictionary) -> Dictionary:
	var labels: Array[String] = []
	for platoon: int in known.platoon_numbers:
		labels.append("%d/%d" % [WarText.number_of(unit), platoon + 1])
	return {
		"name": WarText.units[unit], "label": str(WarText.number_of(unit)), "size": "I", "labels": labels,
		"platoons": known.platoons, "written_at": known.written_at, "located_at": known.located_at,
		"seen_at": _last_seen(known.located_at, known.written_at),
	}


## Shows only the ground this close to a place, in metres.
func show_only_around(at: Vector2, reach: Vector2) -> void:
	var corner := (at - reach).clamp(_ground.bounds().position, _ground.bounds().end - reach * 2.0)
	_ground.shown = Rect2(corner, reach * 2.0)
	_target = at
	queue_redraw()


## Shows at least that much, and more if it takes that to have all of these places on it.
func show_all_of(places: Array[Vector2], reach: Vector2) -> void:
	var around := Rect2(places[0], Vector2.ZERO)
	for place in places:
		around = around.expand(place)
	var room := around.size / 2.0 + Vector2.ONE * AROUND_THE_LAST
	var times := maxf(1.0, maxf(room.x / reach.x, room.y / reach.y))
	show_only_around(around.get_center(), reach * times)


func show_tank_guns(places: Array[Vector2i]) -> void:
	if places != _tank_guns:
		_tank_guns = places
		queue_redraw()


func show_everything() -> void:
	_ground.shown = _ground.bounds()
	_target = _ground.bounds().get_center()
	queue_redraw()


func show_sector(marks: Array[Dictionary], enemies: Array[Dictionary], points: Array[Dictionary], guns: Dictionary, now: int) -> void:
	# Marks fade too slowly to draw them more than once a minute.
	if marks == _marks and enemies == _enemies and points == _points and guns == _guns and WarText.minute(now) == WarText.minute(_now):
		return
	_marks = marks
	_enemies = enemies
	_points = points
	var places: Array[Vector2] = []
	places.assign(points.map(func(point: Dictionary) -> Vector2: return point.at))
	_ground.points = places
	_guns = guns
	_now = now
	queue_redraw()


func show_enemy_units(units: Array[Dictionary]) -> void:
	var sorted := MapSigns.by_size(units)
	if sorted != _enemy_units:
		_enemy_units = sorted
		queue_redraw()


func show_lines(lines: Array[Dictionary]) -> void:
	if lines != _lines:
		_lines = lines
		queue_redraw()


func show_fieldworks(fieldworks: Dictionary, forts: Array[Dictionary]) -> void:
	if fieldworks != _fieldworks or forts != _forts:
		_fieldworks = fieldworks
		_forts = forts
		queue_redraw()


func show_railways(railways: Dictionary) -> void:
	if railways != _railways:
		_railways = railways
		queue_redraw()


func show_supplies(depots: Array[Vector2i], trucks: Array[Vector2i], sleds: Array[Vector2i]) -> void:
	if depots != _depots or trucks != _trucks or sleds != _sleds:
		_depots = depots
		_trucks = trucks
		_sleds = sleds
		queue_redraw()


func show_the_air(missions: Array[Dictionary], guns: Array[Dictionary]) -> void:
	if missions != _air_missions or guns != _air_guns:
		_air_missions = missions
		_air_guns = guns
		queue_redraw()


func show_cut_roads(cut: Array[Vector2i]) -> void:
	if cut != _cut_roads:
		_cut_roads = cut
		queue_redraw()


## The places that the enemy holds between companies and their supplies.
func show_closed_places(places: Array[Vector2i]) -> void:
	if places != _closed_places:
		_closed_places = places
		queue_redraw()


## Where a place on the ground is on this control.
func spot(at: Vector2) -> Vector2:
	return _ground.spot(at)


## Moves the map so that this place is in the middle, unless it is in sight already.
func brings_into_view(at: Vector2) -> void:
	_ground.brings_into_view(at)
	queue_redraw()


func _gui_input(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key and key.pressed and picks_a_place:
		_press(key.keycode)
		return
	var drag := event as InputEventMouseMotion
	if drag and drag.button_mask & (MOUSE_BUTTON_MASK_RIGHT | MOUSE_BUTTON_MASK_MIDDLE):
		_ground.drag(drag.relative)
		queue_redraw()
		return
	var click := event as InputEventMouseButton
	if click == null or not click.pressed or not _ground.is_on_the_map(click.position):
		return
	match click.button_index:
		MOUSE_BUTTON_WHEEL_UP:
			_zoom(1.0 / ZOOM_STEP, click.position)
		MOUSE_BUTTON_WHEEL_DOWN:
			_zoom(ZOOM_STEP, click.position)
		MOUSE_BUTTON_LEFT when picks_a_place:
			place_pressed.emit(_ground.place(click.position))
		MOUSE_BUTTON_LEFT:
			var mark := _mark_near(click.position)
			if mark >= 0:
				mark_pressed.emit(mark)


func _zoom(by: float, at: Vector2) -> void:
	_ground.zoom(by, at)
	queue_redraw()
	accept_event()


func _press(key: Key) -> void:
	if key in ARROWS:
		_target = (_target + ARROWS[key]).clamp(_ground.bounds().position, _ground.bounds().end)
		queue_redraw()
	elif key in [KEY_ENTER, KEY_KP_ENTER]:
		place_pressed.emit(Vector2i(_target))
	else:
		return
	accept_event()


## The mark whose sign or platoon is closest to this spot, or -1 if none is close enough.
func _mark_near(at: Vector2) -> int:
	var nearest := -1
	var closest := CLOSE_ENOUGH
	for index in _marks.size():
		var mark := _marks[index]
		var spots: Array[Vector2] = []
		for platoon: Vector2i in mark.platoons:
			spots.append(spot(platoon))
		if _has_a_sign(mark) and spots:
			spots.append(_sign_of(mark))
		for its in spots:
			if its.distance_to(at) < closest:
				nearest = index
				closest = its.distance_to(at)
	return nearest


## A platoon or a squad is its own sign.
func _has_a_sign(mark: Dictionary) -> bool:
	return not mark.size.begins_with(OWN_SIGN)


## Where the sign of a mark is: above the middle of its platoons.
func _sign_of(mark: Dictionary) -> Vector2:
	var middle := Vector2.ZERO
	for platoon: Vector2i in mark.platoons:
		middle += spot(platoon)
	return middle / mark.platoons.size() - Vector2(0.0, SIGN_ABOVE)


func _draw() -> void:
	_written = _ground.name_boxes()
	if _fieldworks:
		_draw_fieldworks()
	for line in _lines:
		_draw_line_to_hold(line)
	for end in range(0, _cut_roads.size(), 2):
		var stretch := [spot(_cut_roads[end]), spot(_cut_roads[end + 1])]
		_draw_cut_road(stretch[0], stretch[1])
	if _railways:
		_draw_railways()
	for truck in _trucks:
		MapSigns.truck(self, spot(truck))
	for sled in _sleds:
		MapSigns.sled(self, spot(sled))
	if _signs.button_pressed:
		_written.append(key())
	for point in _points:
		_draw_point(point)
	for closed in _closed_places:
		_draw_closed(spot(closed))
	for depot in _depots:
		_draw_depot(depot)
	for mission: Dictionary in _guns.missions:
		_draw_mission(mission)
	for unit in _enemy_units:
		_draw_enemy_unit(unit)
	for enemies in _enemies:
		if enemies.is_surrounded or _enemy_units.is_empty():
			_draw_enemies(enemies)
	for gun in _tank_guns:
		_draw_tank_gun(spot(gun))
	for at: Vector2i in _guns.positions:
		_draw_guns(spot(at))
	for fort in _forts:
		_draw_fort(fort)
	match aims_with:
		"guns":
			for at: Vector2i in _guns.positions:
				_draw_reach(at, _guns.range)
		"fort":
			for fort in _forts:
				_draw_reach(fort.at, fort.reach)
	for guns in _air_guns:
		var box := _air_gun(guns)
		_draw_box("air_gun", box, FINNISH)
		_written.append(box)
	for mission in _air_missions:
		_draw_air_mission(mission)
	# Whatever is chosen comes on top, where nothing hides it.
	for chosen: bool in [false, true]:
		for mark in _marks:
			if mark.get("chosen", false) == chosen and mark.platoons:
				_draw_mark(mark)
	if _own.is_finite():
		_draw_own()
	for point in _points:
		_name_point(point)
	for line in _lines:
		MapSigns.name_along(self, PackedVector2Array(Array(line.course).map(spot)), line.name, _written)
	if picks_a_place:
		_draw_target()
	if _signs.button_pressed:
		_draw_key()


## The line that the division holds is a trench without gaps, and those it can go to have gaps.
func _draw_line_to_hold(line: Dictionary) -> void:
	var course := PackedVector2Array(Array(line.course).map(spot))
	MapSigns.trench(self, course, 4.0 if line.is_held else 2.5, line.is_held)


## Headquarters doesn't know the trenches of the Soviets, but smoke is seen from afar.
func _draw_fieldworks() -> void:
	for end in range(0, _fieldworks.own_trenches * 2, 2):
		MapSigns.trench(self, [spot(_fieldworks.trenches[end]), spot(_fieldworks.trenches[end + 1])], 2.0)
	var wide := maxf(_ground.pixels(_fieldworks.fire_width), 3.0)
	for index: int in _fieldworks.fires.size():
		var color := FIRE if index < _fieldworks.burning else BURNT
		draw_rect(_around(spot(_fieldworks.fires[index]), Vector2.ONE * wide), color)
	for village: Vector2i in _fieldworks.to_burn:
		draw_arc(spot(village), POINT, 0.0, TAU, 32, FIRE, 2.0, true)
		_write_below(spot(village) + Vector2(0.0, POINT + SMALL), "To be burnt", FIRE)
	for bunker: Vector3 in _fieldworks.bunkers:
		var at := spot(Vector2(bunker.x, bunker.y))
		draw_rect(_around(at, Vector2(12.0, 9.0)), INK, false, 2.0)
		_write_below(at + Vector2(0.0, 4.0 + SMALL), "Bunker, %d%% done" % floori(bunker.z * 100.0), INK)


## A battalion of the division's artillery.
func _draw_guns(at: Vector2) -> void:
	var box := _around(at, ENEMY)
	_draw_box("artillery", box, FINNISH)
	_written.append(box)


func _draw_reach(from: Vector2i, metres: float) -> void:
	draw_arc(spot(from), _ground.pixels(metres), 0.0, TAU, 128, FIRE, 2.0, true)


func _draw_fort(fort: Dictionary) -> void:
	var at := _fort(fort)
	MapSigns.fort(self, at)
	_written.append(_around(at, FORT))
	_write_above(at - Vector2(0.0, FORT.y / 2.0 + 5.0), "Fort %s, %d shells" % [fort.name, fort.shells], FINNISH)


func _fort(fort: Dictionary) -> Vector2:
	return spot(fort.at) - Vector2(0.0, FORT.y / 2.0)


## It stands at a station, which has a sign of its own.
func _draw_depot(depot: Vector2i) -> void:
	var at := spot(depot) + DEPOT
	draw_line(spot(depot), at, INK, 1.5)
	MapSigns.depot(self, at)
	_written.append(_around(at, DEPOT_SIZE))
	_write_below(at + Vector2(0.0, DEPOT_SIZE.y / 2.0 + SMALL), "Supply depot", FINNISH)


## Anti-aircraft guns stand at places that have signs already.
func _air_gun(guns: Dictionary) -> Rect2:
	return _around(spot(guns.at) + AIR_GUN, ENEMY)


func _draw_air_mission(mission: Dictionary) -> void:
	var at := spot(mission.at)
	draw_circle(at, AIRCRAFT, Color(PAPER, 0.75))
	draw_arc(at, AIRCRAFT, 0.0, TAU, 40, FINNISH, 2.0, true)
	draw_set_transform(at - Vector2(2.0, 2.0), 0.0, Vector2.ONE * 1.3)
	MapSigns.aircraft(self, Vector2.ZERO, mission.mission)
	draw_set_transform(Vector2.ZERO)
	_write_below(at + Vector2(0.0, AIRCRAFT + SMALL), "%s at %s" % [WarText.AIR_MISSIONS[mission.mission], WarText.clock(mission.arrives_at)], FINNISH)


## A flag for whoever held it at the last midnight, with a cross for the Finns and a crossed-out one
## for the Soviets. Major points have a star below it.
func _draw_point(point: Dictionary) -> void:
	var at := spot(point.at)
	_draw_flag(at, point.held_by == "finns", point.is_major)
	if point.held_by != "finns" and point.has_guns:
		_draw_box("artillery", _around(at + Vector2(-ENEMY.x / 2.0 - (MapSigns.MAJOR_POINT if point.is_major else 4.0), 2.0), ENEMY), SOVIET)


func _draw_flag(at: Vector2, is_finnish: bool, is_major: bool) -> void:
	if is_major:
		MapSigns.strategic_point(self, at, is_finnish, true)
	else:
		draw_circle(at, 2.5, INK)
	# The pole stands right on the place, or on the disc of a major point.
	var foot := at - Vector2(0.0, MapSigns.MAJOR_POINT if is_major else 0.0)
	var flag := Rect2(foot + Vector2(0.0, -15.0), Vector2(14.0, 11.0))
	draw_line(foot, flag.position, INK, 2.0)
	draw_rect(flag, FINNISH if is_finnish else SOVIET)
	if is_finnish:
		draw_line(flag.position + Vector2(0.0, 5.5), flag.position + Vector2(14.0, 5.5), PAPER, 2.5)
		draw_line(flag.position + Vector2(5.0, 0.0), flag.position + Vector2(5.0, 11.0), PAPER, 2.5)
	else:
		draw_line(flag.position, flag.end, PAPER, 2.0)
		draw_line(flag.position + Vector2(14.0, 0.0), flag.position + Vector2(0.0, 11.0), PAPER, 2.0)


## The ground may have its name already. Major points are always called so.
func _name_point(point: Dictionary) -> void:
	if not Rect2(Vector2.ZERO, size).grow(POINT + SMALL).has_point(spot(point.at)):
		return
	var words: PackedStringArray = []
	if not _ground.has_name_at(point.at, point.name):
		words.append(point.name)
	if point.is_major:
		words.append("major point" if words else "Major point")
	if words.is_empty():
		return
	var text := ", ".join(words)
	var at := spot(point.at)
	if at.y + POINT + SMALL < size.y:
		_write_below(at + Vector2(0.0, POINT + SMALL), text, INK)
	else:
		_write_above(at - Vector2(0.0, POINT), text, INK)


func _get_tooltip(at: Vector2) -> String:
	for gun in _tank_guns:
		if _around(spot(gun) + GUN, ENEMY).has_point(at):
			return "An anti-tank gun of the regiment"
	for guns: Vector2i in _guns.positions:
		if _around(spot(guns), ENEMY).has_point(at):
			return "A battalion of our artillery. Its guns reach %.1f km" % (_guns.range / 1000.0)
	for fort in _forts:
		if _around(_fort(fort), FORT).has_point(at):
			return "The coastal fort %s has naval guns: %s, which reach %d km" % [fort.name, fort.guns, roundi(fort.reach / 1000.0)]
	var unit := MapSigns.enemy_unit_at(_enemy_units, at, spot)
	if unit:
		return WarText.enemy_unit(unit, true)
	for depot in _depots:
		if _around(spot(depot) + DEPOT, DEPOT_SIZE).has_point(at):
			return "The supply depot of the division, with its ammunition, shells, food and fuel"
	for truck in _trucks:
		if spot(truck).distance_to(at) < NEAR:
			return "A truck with supplies"
	for sled in _sleds:
		if spot(sled).distance_to(at) < NEAR:
			return "A column of horse sleds with supplies"
	for waits: bool in [false, true] if _railways else []:
		for train: Vector2i in _railways.waiting if waits else _railways.trains:
			if spot(train).distance_to(at) < NEAR:
				return "A train that waits until the railway is mended" if waits else "A train with supplies"
	for guns in _air_guns:
		if _air_gun(guns).has_point(at):
			return "Against aircraft: %s" % WarText.air_guns(guns)
	for point in _points:
		if spot(point.at).distance_to(at) <= POINT:
			var holder := "The Finns" if point.held_by == "finns" else "The Soviets"
			return "%s, %s. %s held it at midnight." % [point.name, MapSigns.kind_of_point(point), holder]
	var near := _mark_near(at)
	if near < 0:
		for landmark in _ground.landmarks():
			if landmark.spot.distance_to(at) < NEAR:
				return landmark.name if landmark.name.ends_with("station") else "%s, %s" % [landmark.name, LANDMARKS[landmark.kind]]
		return ""
	var mark := _marks[near]
	if "men" not in mark:
		return mark.name
	var told := "%s, %d men and %d lost at %s" % [mark.name, mark.men, mark.losses, WarText.clock(mark.written_at)]
	if mark.get("is_cut_off", false):
		told += ". It is cut off from its supplies"
	return told if mark.seen_at == 0 else "%s. Other Finns saw it here at %s" % [told, WarText.clock(mark.seen_at)]


func _draw_own() -> void:
	if _ordered_to.distance_to(_own) > ordered_within:
		var to := spot(_ordered_to)
		draw_dashed_line(spot(_own), to, ORDERED, 2.5, 9.0)
		draw_arc(to, 11.0, 0.0, TAU, 32, ORDERED, 3.0, true)
		_write_below(to + Vector2(0.0, 11.0 + SMALL), "Your Order", ORDERED)
	if _marches_to.is_finite():
		draw_dashed_line(spot(_own), spot(_marches_to), INK, 2.0, 5.0)
		draw_circle(spot(_marches_to), 4.0, INK)
	var box := Rect2(spot(_own) - PLATOON / 2.0, PLATOON)
	draw_rect(box.grow(5.0), INK)
	draw_rect(box.grow(3.0), CHOSEN)
	draw_rect(box, FINNISH)
	_draw_type("infantry", box, PAPER)
	_write_above(spot(_own) - Vector2(0.0, PLATOON.y / 2.0 + 10.0), own_name, INK)


func _draw_target() -> void:
	var at := spot(_target)
	for line: Array in [[PAPER, 6.0], [INK, 2.0]]:
		draw_arc(at, 12.0, 0.0, TAU, 32, line[0], line[1], true)
		for way: Vector2 in [Vector2.UP, Vector2.DOWN, Vector2.LEFT, Vector2.RIGHT]:
			draw_line(at + way * 6.0, at + way * 20.0, line[0], line[1])


func _draw_mission(mission: Dictionary) -> void:
	var at := spot(mission.at)
	var reach := _ground.pixels(_guns.reach)
	if mission.is_firing:
		draw_circle(at, reach, Color(FIRE, 0.35))
	draw_arc(at, reach, 0.0, TAU, 48, FIRE, 2.5, true)
	draw_line(at - Vector2(8.0, 0.0), at + Vector2(8.0, 0.0), FIRE, 2.0)
	draw_line(at - Vector2(0.0, 8.0), at + Vector2(0.0, 8.0), FIRE, 2.0)
	_write_below(at + Vector2(0.0, reach + 16.0), "Our guns fire" if mission.is_firing else "Our guns are told", FIRE)


func _draw_enemies(enemies: Dictionary) -> void:
	var left := _left_after(enemies.seen_at, ENEMY_FADES)
	var at := spot(enemies.at)
	var types: Array[String] = []
	if enemies.men > 0:
		types.append("infantry")
	if enemies.tanks > 0:
		types.append("tanks")
	# Side by side, with the place in the middle.
	var apart := ENEMY.x + 5.0
	if enemies.is_surrounded:
		MapSigns.surrounded(self, at)
	for index in types.size():
		var middle := at + Vector2((index - (types.size() - 1) / 2.0) * apart, 0.0)
		_draw_box(types[index], _around(middle, ENEMY), SOVIET, left)
	var below := 40.0 if enemies.is_surrounded else ENEMY.y / 2.0 + 15.0
	_write_below(at + Vector2(0.0, below), "%s, %s" % [WarText.clock(enemies.seen_at), WarText.enemies_in_short(enemies)], Color(SOVIET, left))


func _draw_enemy_unit(unit: Dictionary) -> void:
	var around := 0.0 if unit.size == "platoon" else _ground.pixels(unit.reach)
	MapSigns.enemy_unit(self, spot(unit.at), around, unit, MapSigns.left_of(unit, _now))
	_written.append(MapSigns.box_of_an_enemy_unit(spot(unit.at), unit))


## The gun's sign, with a line to its place, because a platoon stands there too.
func _draw_tank_gun(at: Vector2) -> void:
	draw_line(at, at + GUN, INK, 1.5)
	var box := _around(at + GUN, ENEMY)
	_draw_box("tank_gun", box, FINNISH)
	_written.append(box)


func _around(middle: Vector2, extent: Vector2) -> Rect2:
	return Rect2(middle - extent / 2.0, extent)


func _draw_box(type: String, box: Rect2, fill: Color, left := 1.0) -> void:
	draw_rect(box.grow(1.5), Color(PAPER, left))
	draw_rect(box, Color(fill, left))
	_draw_type(type, box, Color(PAPER, left))


## What is inside the box.
func _draw_type(type: String, box: Rect2, color: Color) -> void:
	var middle := box.get_center()
	var right_above := box.position + Vector2(box.size.x, 0.0)
	var left_below := box.position + Vector2(0.0, box.size.y)
	match type:
		"infantry":
			draw_line(box.position, box.end, color, 1.5, true)
			draw_line(right_above, left_below, color, 1.5, true)
		"tanks":
			var oval: PackedVector2Array = []
			for step in 25:
				oval.append(middle + Vector2.from_angle(step * TAU / 24.0) * box.size * Vector2(0.36, 0.3))
			draw_polyline(oval, color, 1.5, true)
		"tank_gun":
			draw_polyline([left_below, Vector2(middle.x, box.position.y), box.end], color, 2.0, true)
		"artillery":
			draw_circle(middle, box.size.y * 0.27, color, true, -1.0, true)
		"air_gun":
			var radius := box.size.y * 0.35
			draw_arc(Vector2(middle.x, box.end.y - 3.0), radius * 1.6, PI, TAU, 16, color, 2.0, true)
		"patrol":
			draw_line(right_above, left_below, color, 1.5, true)
		"leader":
			# A flag on a pole.
			var foot := Vector2(middle.x - box.size.y * 0.25, box.end.y - 2.0)
			var top := Vector2(foot.x, box.position.y + 2.0)
			draw_line(foot, top, color, 1.5)
			draw_colored_polygon([top, top + Vector2(box.size.y * 0.6, box.size.y * 0.2), top + Vector2(0.0, box.size.y * 0.4)], color)


## The corner where the signs are explained.
## What the list that explains the signs covers, if it is open.
func key() -> Rect2:
	if not _signs.button_pressed:
		return Rect2()
	var extent := MapSigns.key_size(_key_lines().size(), _signs.position.y - KEY_GAP * 2.0)
	return Rect2(Vector2(KEY_GAP, _signs.position.y - extent.y - KEY_GAP), extent)


## Only the General's map has Strategic Points, artillery and Patrols, and only a Squad Leader's a leader.
func _types_shown() -> Array[String]:
	var has_leader := _marks.any(func(mark: Dictionary) -> bool: return mark.get("type") == "leader")
	var shown: Array[String] = ["infantry", "tanks", "tank_gun"]
	if has_leader:
		shown.append("leader")
	if _points:
		shown.append_array(["artillery", "patrol"])
	if _air_guns:
		shown.append("air_gun")
	return shown


## Every sign that this map can show.
func _key_lines() -> Array[Dictionary]:
	var lines: Array[Dictionary] = []
	if _ground.is_the_isthmus():
		lines = MapSigns.lines_of_the_ground(self)
	else:
		lines = MapSigns.lines_of_the_covers(self)
		lines.append(MapSigns.cover(self, "Ice", MapColors.WATERS[2]))
		for its: Array in [["River", "river", 4.0], ["Road", "road", 3.0]]:
			lines.append(MapSigns.line(its[0], func(at: Vector2) -> void: draw_line(at - ASIDE, at + ASIDE, MapColors.of(its[1]), its[2])))
		lines.append(MapSigns.line("Hill", func(at: Vector2) -> void: draw_arc(at, 9.0, 0.0, TAU, 24, GroundMap.CONTOUR, 1.5, true)))
	for type in _types_shown():
		lines.append(MapSigns.line(TYPES[type], func(at: Vector2) -> void: _draw_box(type, _around(at, ENEMY), INK)))
	if _enemy_units:
		lines.append_array(MapSigns.lines_of_the_enemy(self, ["platoon", "company", "battalion", "regiment"]))
	if _lines:
		lines.append(MapSigns.line("Line to go to", func(at: Vector2) -> void: MapSigns.trench(self, [at - ASIDE, at + ASIDE], 2.5, false)))
	if _depots:
		lines.append(MapSigns.line("Supply depot", func(at: Vector2) -> void: MapSigns.depot(self, at)))
		lines.append(MapSigns.line("Truck", func(at: Vector2) -> void: MapSigns.truck(self, at)))
		lines.append(MapSigns.line("Horse sleds", func(at: Vector2) -> void: MapSigns.sled(self, at)))
	if _points:
		lines.append_array(MapSigns.lines_of_the_points(func(at: Vector2, is_ours: bool, is_major: bool) -> void:
			if is_major:
				MapSigns.strategic_point(self, at, is_ours, true)
			else:
				_draw_flag(at + Vector2(0.0, 7.0), is_ours, false)))
		lines.append(MapSigns.line("No supplies here", func(at: Vector2) -> void: _draw_cut_road(at - ASIDE, at + ASIDE)))
		lines.append(MapSigns.line("Cuts our men off", _draw_closed, 0.5))
		lines.append(MapSigns.line("Cut off", func(at: Vector2) -> void: MapSigns.cut_off(self, at), 0.45))
	if _railways:
		lines.append(MapSigns.line("Train", func(at: Vector2) -> void: MapSigns.train(self, at, false)))
		lines.append(MapSigns.line("Train that waits", func(at: Vector2) -> void: MapSigns.train(self, at, true)))
		lines.append(MapSigns.line("Repair crew", func(at: Vector2) -> void: MapSigns.repair_crew(self, at)))
		lines.append(MapSigns.line("Cut", _draw_cut))
	if _fieldworks:
		lines.append(MapSigns.line("Houses on fire", func(at: Vector2) -> void: draw_rect(_around(at, Vector2.ONE * ENEMY.y), FIRE)))
		lines.append(MapSigns.line("Burnt down", func(at: Vector2) -> void: draw_rect(_around(at, Vector2.ONE * ENEMY.y), BURNT)))
		lines.append(MapSigns.line("Fort with naval guns", func(at: Vector2) -> void: MapSigns.fort(self, at), 0.7))
		for flight: Array in Flights.SIGNS:
			lines.append(Flights.line(self, flight))
	lines.append(MapSigns.line("Finns", func(at: Vector2) -> void: draw_rect(_around(at, ENEMY), FINNISH)))
	lines.append(MapSigns.line("Surrounded", func(at: Vector2) -> void: MapSigns.surrounded(self, at), 0.45))
	lines.append(MapSigns.line("Soviets", func(at: Vector2) -> void: draw_rect(_around(at, ENEMY), SOVIET)))
	return lines


func _draw_key() -> void:
	MapSigns.draw_key(self, key(), _key_lines())


## Whatever is cut has a cross.
func _draw_railways() -> void:
	for train: Vector2i in _railways.trains:
		MapSigns.train(self, spot(train), false)
	for train: Vector2i in _railways.waiting:
		MapSigns.train(self, spot(train), true)
	for crew: Vector2i in _railways.crews:
		MapSigns.repair_crew(self, spot(crew))
	for cut: Vector2i in _railways.cuts:
		_draw_cut(spot(cut))


func _draw_cut(at: Vector2) -> void:
	for width: Array in [[5.0, PAPER], [2.5, SOVIET]]:
		draw_line(at - Vector2(5.0, 5.0), at + Vector2(5.0, 5.0), width[1], width[0])
		draw_line(at + Vector2(-5.0, 5.0), at + Vector2(5.0, -5.0), width[1], width[0])


## Nothing gets past the place in this ring.
func _draw_closed(at: Vector2) -> void:
	for width: Array in [[6.0, PAPER], [3.0, SOVIET]]:
		draw_arc(at, POINT, 0.0, TAU, 32, width[1], width[0], true)
		draw_line(at + Vector2(-POINT, -POINT) * sqrt(0.5), at + Vector2(POINT, POINT) * sqrt(0.5), width[1], width[0])


func _draw_cut_road(from: Vector2, to: Vector2) -> void:
	draw_line(from, to, PAPER, 9.0)
	draw_line(from, to, SOVIET, 5.0)


func _draw_mark(mark: Dictionary) -> void:
	for way: Array in mark.get("ways", []):
		draw_dashed_line(spot(way[0]), spot(way[1]), FINNISH, 2.5, 9.0)
		draw_arc(spot(way[1]), 9.0, 0.0, TAU, 24, FINNISH, 2.5, true)
	if "patrol" in mark:
		var goal := spot(mark.patrol.to)
		draw_dashed_line(spot(mark.platoons[mark.platoons.size() / 2]), goal, FINNISH, 1.5, 3.0)
		_draw_box("patrol", _around(goal, ENEMY), FINNISH)
		_write_below(goal + Vector2(0.0, ENEMY.y / 2.0 + SMALL), "Patrol of the %s, ordered %s" % [mark.name, WarText.clock(mark.patrol.written_at)], FINNISH)
	var is_chosen: bool = mark.get("chosen", false)
	var its_size := (Vector2.ONE * _ground.pixels(FRONT)).clamp(PLATOON_AT_LEAST, PLATOON)
	# Under the sign of its unit, a platoon shows only once there is room for it.
	var shows_platoons := is_chosen or not _has_a_sign(mark) or its_size > PLATOON_AT_LEAST
	for index: int in mark.platoons.size() if shows_platoons else 0:
		var box := Rect2(spot(mark.platoons[index]) - its_size / 2.0, its_size)
		var fill := _fades_after(mark.located_at[index])
		if is_chosen:
			draw_rect(box.grow(3.5), INK)
			draw_rect(box.grow(2.0), CHOSEN)
		else:
			draw_rect(box.grow(1.0), PAPER)
		draw_rect(box, fill)
		_draw_type(mark.get("type", "infantry"), box, _readable_on(fill))
		if its_size == PLATOON:
			_number(Vector2(box.get_center().x, box.end.y + SMALL), mark.labels[index], HORIZONTAL_ALIGNMENT_CENTER)
	if _has_a_sign(mark):
		_draw_sign(mark, _fades_after(_last_located(mark)))


## When other Finns last saw any part of it after its own Report, or 0.
static func _last_seen(located_at: PackedInt64Array, written_at: int) -> int:
	return Array(located_at).reduce(func(last: int, at: int) -> int: return maxi(last, at) if at > written_at else last, 0)


## When Headquarters last heard where any part of it is.
func _last_located(mark: Dictionary) -> int:
	var times: PackedInt64Array = mark.located_at
	return mark.written_at if times.is_empty() else Array(times).max()


func _fades_after(located_at: int) -> Color:
	return PAPER.lerp(FINNISH, _left_after(located_at, UNIT_FADES))


## A box with a line to its platoons, and the bars of its size on top.
func _draw_sign(mark: Dictionary, fill: Color) -> void:
	var at := _sign_of(mark)
	var has_room := _ground.pixels(FRONT) >= PLATOON.x
	var its_size := SIGN if has_room or is_small or mark.get("chosen", false) else SIGN_FROM_AFAR
	var box := Rect2(at - its_size / 2.0, its_size)
	draw_line(at, at + Vector2(0.0, SIGN_ABOVE), INK, 1.5)
	if mark.get("is_cut_off", false):
		MapSigns.cut_off(self, at)
	if mark.get("chosen", false):
		draw_rect(box.grow(5.0), INK)
		draw_rect(box.grow(3.0), CHOSEN)
	else:
		draw_rect(box.grow(1.5), PAPER)
	draw_rect(box, fill)
	_draw_type("infantry", box, _readable_on(fill))
	_number(Vector2(box.end.x + 5.0, box.get_center().y + SMALL * 0.36), mark.label, HORIZONTAL_ALIGNMENT_LEFT)
	var bars: int = mark.size.length()
	for bar in bars:
		var foot := box.position + Vector2(its_size.x / 2.0 + (bar - (bars - 1) / 2.0) * 5.0, -2.0)
		draw_line(foot, foot - Vector2(0.0, 7.0), PAPER, 5.0)
		draw_line(foot, foot - Vector2(0.0, 6.0), INK, 2.5)
	_written.append(box)
	# On the whole map there is room for only a few of these.
	if is_small or "men" not in mark or not (has_room or mark.get("chosen", false)):
		return
	_write_above(box.position + Vector2(its_size.x / 2.0, -10.0), "%s, %d men, %d lost" % [WarText.clock(mark.written_at), mark.men, mark.losses], INK)


func _readable_on(fill: Color) -> Color:
	return Color.BLACK if fill.srgb_to_linear().get_luminance() > LIGHT else Color.WHITE


## The number of a unit next to its sign, which stays there whatever else is written.
func _number(at: Vector2, text: String, side: HorizontalAlignment) -> void:
	var font := get_theme_default_font()
	if side == HORIZONTAL_ALIGNMENT_CENTER:
		at.x -= font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, SMALL - 1).x / 2.0
	draw_string_outline(font, at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, SMALL - 1, 5, PAPER)
	draw_string(font, at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, SMALL - 1, INK)


## How strong a mark still is.
func _left_after(written_at: int, fades: float) -> float:
	return lerpf(1.0, FADED, clampf((_now - written_at) / fades, 0.0, 1.0))


func _write_above(at: Vector2, text: String, color: Color) -> void:
	_write(at, text, color, -SMALL)


func _write_below(at: Vector2, text: String, color: Color) -> void:
	_write(at, text, color, SMALL)


## Centered on this spot, or as far from it as it takes to stay clear of other text. A light edge
## keeps it readable on any ground.
func _write(at: Vector2, text: String, color: Color, away: float) -> void:
	if not Rect2(Vector2.ZERO, size).has_point(at):
		return
	var font := get_theme_default_font()
	var wide := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, SMALL).x
	var corner := at - Vector2(wide / 2.0, SMALL)
	corner.x = clampf(corner.x, 0.0, size.x - wide)
	if corner.y + SMALL > size.y:
		corner.y = size.y - SMALL
		away = -SMALL
	var box := Rect2(corner, Vector2(wide, SMALL))
	while _written.any(box.intersects):
		box.position.y += away
	_written.append(box)
	var left := box.position + Vector2(0.0, SMALL)
	draw_string_outline(font, left, text, HORIZONTAL_ALIGNMENT_LEFT, -1, SMALL, 5, PAPER)
	draw_string(font, left, text, HORIZONTAL_ALIGNMENT_LEFT, -1, SMALL, Color(color, maxf(color.a, 0.8)))
