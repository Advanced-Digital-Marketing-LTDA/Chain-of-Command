class_name MapSigns
## The signs that every map draws the same way, and the list that explains them.

const FINNISH := Color(0.08, 0.22, 0.5)
const SOVIET := Color(0.55, 0.05, 0.05)
const PAPER := Color(0.97, 0.97, 0.94)
const INK := Color(0.12, 0.15, 0.2)
const SMALL := 13
const TITLE := 15
## A trench has a tooth every so many pixels, this long, on the side of the enemy.
const TEETH_APART := 9.0
const TOOTH := 6.0
## How finely a line is followed to write along it, in pixels.
const STEP := 4.0
## From far away, a line is too short for its name. It gets one from this part of the name's length on.
const NAMED_FROM := 0.6
## In the list, a sign has this much room, and each line is so high.
const SAMPLE := Vector2(34.0, 24.0)
## How much of it a color of the ground fills.
const COVER := Vector2(28.0, 16.0)
const COLUMN := 184.0
const GAP := 8.0
## How large the signs of Strategic Points are, from the middle to the edge.
const MAJOR_POINT := 14.0
const MINOR_POINT := 7.0
## What stands above the sign of an enemy unit, and how large that is.
const ENEMY_UNITS: Dictionary[String, Array] = {
	"platoon": ["•••", Vector2(16.0, 11.0)], "company": ["I", Vector2(18.0, 12.0)], "battalion": ["II", Vector2(22.0, 14.0)], "regiment": ["III", Vector2(26.0, 17.0)],
	"division": ["XX", Vector2(44.0, 24.0)], "corps": ["XXX", Vector2(50.0, 28.0)], "army": ["XXXX", Vector2(56.0, 32.0)],
}
## How much is left of a mark of the enemy before it goes.
const FADED := 0.55
## How much of the area that an enemy unit was seen in its color hides.
const AREA := 0.1
## No sign reaches further than this from its spot.
const LARGEST := 40.0

## A bomber has two engines and a wide wing, a fighter is small and short, and a plane for reconnaissance has
## one long straight wing. All of them fly to the top.
const BOMBER: PackedVector2Array = [
	Vector2(0, -12), Vector2(2, -9), Vector2(2, -4), Vector2(5, -4), Vector2(5, -8), Vector2(8, -8), Vector2(8, -3),
	Vector2(17, 0), Vector2(17, 3), Vector2(2, 3), Vector2(1.5, 9), Vector2(7, 10), Vector2(7, 13),
	Vector2(-7, 13), Vector2(-7, 10), Vector2(-1.5, 9), Vector2(-2, 3), Vector2(-17, 3), Vector2(-17, 0),
	Vector2(-8, -3), Vector2(-8, -8), Vector2(-5, -8), Vector2(-5, -4), Vector2(-2, -4), Vector2(-2, -9),
]
const FIGHTER: PackedVector2Array = [
	Vector2(0, -11), Vector2(2.5, -9), Vector2(2.5, -4), Vector2(10, 1), Vector2(9, 4), Vector2(2, 2), Vector2(1, 7),
	Vector2(4, 10), Vector2(-4, 10), Vector2(-1, 7), Vector2(-2, 2), Vector2(-9, 4), Vector2(-10, 1), Vector2(-2.5, -4),
	Vector2(-2.5, -9),
]
const SCOUT: PackedVector2Array = [
	Vector2(-1.5, -10), Vector2(1.5, -10), Vector2(1.5, -5), Vector2(15, -5), Vector2(15, -1), Vector2(1.5, -1),
	Vector2(1, 8), Vector2(5, 8), Vector2(5, 11), Vector2(-5, 11), Vector2(-5, 8), Vector2(-1, 8), Vector2(-1.5, -1),
	Vector2(-15, -1), Vector2(-15, -5), Vector2(-1.5, -5),
]
## The widest of them all, with four engines and a thick body.
const TRANSPORT: PackedVector2Array = [
	Vector2(-2.5, -11), Vector2(2.5, -11), Vector2(3, -4), Vector2(6, -4), Vector2(6, -7), Vector2(8, -7), Vector2(8, -4),
	Vector2(12, -3), Vector2(12, -6), Vector2(14, -6), Vector2(14, -3), Vector2(20, -2), Vector2(20, 2), Vector2(3, 3),
	Vector2(2, 9), Vector2(8, 10), Vector2(8, 13), Vector2(-8, 13), Vector2(-8, 10), Vector2(-2, 9), Vector2(-3, 3),
	Vector2(-20, 2), Vector2(-20, -2), Vector2(-14, -3), Vector2(-14, -6), Vector2(-12, -6), Vector2(-12, -3),
	Vector2(-8, -4), Vector2(-8, -7), Vector2(-6, -7), Vector2(-6, -4), Vector2(-3, -4),
]
const BATTLESHIP: PackedVector2Array = [
	Vector2(-23, 2), Vector2(-13, 2), Vector2(-13, -2), Vector2(-7, -2), Vector2(-7, 2), Vector2(-4, 2), Vector2(-4, -6),
	Vector2(-2, -6), Vector2(-2, -13), Vector2(0, -13), Vector2(0, -6), Vector2(2, -6), Vector2(2, -9), Vector2(5, -9),
	Vector2(5, 2), Vector2(7, 2), Vector2(7, -2), Vector2(13, -2), Vector2(13, 2), Vector2(22, 2), Vector2(19, 9), Vector2(-18, 9),
]
const AIRCRAFT: Dictionary[String, PackedVector2Array] = {"bombers": BOMBER, "fighters": FIGHTER, "scouts": SCOUT, "transports": TRANSPORT}


## Whether a sign at this spot can be seen. Far outside of a map, its corners are too close together for the
## engine to fill what is between them.
static func _is_near(on: Control, at: Vector2) -> bool:
	return Rect2(Vector2.ZERO, on.size).grow(LARGEST).has_point(at)


static func _shape(on: Control, at: Vector2, corners: PackedVector2Array, fill: Color, times := 1.0) -> void:
	var its := Transform2D(0.0, Vector2.ONE * times, 0.0, at) * corners
	var around := its.duplicate()
	around.append(its[0])
	on.draw_polyline(around, PAPER, 4.0, true)
	on.draw_colored_polygon(its, fill)


## The aircraft of an Air Mission, with what they do beside them: bombs, a gunsight an eye or a crate on a parachute.
static func aircraft(on: Control, at: Vector2, mission: String, fill := FINNISH) -> void:
	if not _is_near(on, at):
		return
	var kind := WarText.FLOWN_BY[mission]
	_shape(on, at, AIRCRAFT[kind], fill)
	var badge := at + Vector2(15.0, 11.0)
	on.draw_circle(badge, 9.0, PAPER)
	on.draw_arc(badge, 8.0, 0.0, TAU, 24, fill, 1.5, true)
	match kind:
		"bombers":
			for aside: float in [-2.8, 2.8]:
				on.draw_circle(badge + Vector2(aside, 1.5), 2.0, fill)
				on.draw_rect(Rect2(badge + Vector2(aside - 1.5, -4.5), Vector2(3.0, 5.0)), fill)
		"transports":
			on.draw_arc(badge + Vector2(0.0, -0.5), 5.0, PI, TAU, 12, fill, 1.5, true)
			for aside: float in [-5.0, 5.0]:
				on.draw_line(badge + Vector2(aside, -0.5), badge + Vector2(0.0, 4.0), fill, 1.0)
			on.draw_rect(Rect2(badge + Vector2(-2.0, 2.0), Vector2(4.0, 4.0)), fill)
		"fighters":
			on.draw_arc(badge, 3.5, 0.0, TAU, 16, fill, 1.5, true)
			for way: Vector2 in [Vector2.UP, Vector2.DOWN, Vector2.LEFT, Vector2.RIGHT]:
				on.draw_line(badge + way * 2.0, badge + way * 6.5, fill, 1.5)
		"scouts":
			on.draw_arc(badge + Vector2(0.0, 4.0), 6.5, PI * 1.2, PI * 1.8, 12, fill, 1.5, true)
			on.draw_arc(badge - Vector2(0.0, 4.0), 6.5, PI * 0.2, PI * 0.8, 12, fill, 1.5, true)
			on.draw_circle(badge, 2.0, fill)


## A ring with teeth towards those inside, who have no road behind them any more.
static func surrounded(on: Control, at: Vector2) -> void:
	_ring_with_teeth(on, at, FINNISH)


## The same ring of the enemy, around our own men whom no supplies can reach.
static func cut_off(on: Control, at: Vector2) -> void:
	_ring_with_teeth(on, at, SOVIET)


static func _ring_with_teeth(on: Control, at: Vector2, color: Color) -> void:
	if not _is_near(on, at):
		return
	on.draw_arc(at, 25.0, 0.0, TAU, 40, PAPER, 6.0, true)
	on.draw_arc(at, 25.0, 0.0, TAU, 40, color, 3.0, true)
	for tooth in 12:
		var way := Vector2.from_angle(tooth * TAU / 12.0)
		on.draw_line(at + way * 25.0, at + way * 19.0, color, 2.0)


## An enemy unit as `WarSession.enemy_units()` describes it, in the area that it was seen in, this far around in
## pixels. Divisions and whoever has some have their name in the box, or a question mark until someone finds it out.
static func enemy_unit(on: Control, at: Vector2, around: float, unit: Dictionary, left: float) -> void:
	if not Rect2(Vector2.ZERO, on.size).grow(LARGEST + around).has_point(at):
		return
	var color := Color(SOVIET, left)
	var box := box_of_an_enemy_unit(at, unit)
	if around > box.size.x / 2.0:
		enemy_area(on, at, around, left)
	on.draw_rect(box.grow(1.5), Color(PAPER, left))
	on.draw_rect(box, color)
	if box.size.x > 2.0 * COVER.y:
		var title: String = unit.name.get_slice(" ", 0) if unit.name else "?"
		on.draw_string(on.get_theme_default_font(), Vector2(box.position.x, at.y + TITLE * 0.36), title, HORIZONTAL_ALIGNMENT_CENTER, box.size.x, TITLE, PAPER)
	elif unit.men > 0:
		on.draw_line(box.position, box.end, Color(PAPER, left), 1.5, true)
		on.draw_line(Vector2(box.end.x, box.position.y), Vector2(box.position.x, box.end.y), Color(PAPER, left), 1.5, true)
	else:
		on.draw_arc(at, box.size.y * 0.3, 0.0, TAU, 20, Color(PAPER, left), 1.5, true)
	var font := on.get_theme_default_font()
	var above := Vector2(at.x - 30.0, box.position.y - 3.0)
	on.draw_string_outline(font, above, ENEMY_UNITS[unit.size][0], HORIZONTAL_ALIGNMENT_CENTER, 60.0, SMALL, 4, PAPER)
	on.draw_string(font, above, ENEMY_UNITS[unit.size][0], HORIZONTAL_ALIGNMENT_CENTER, 60.0, SMALL, SOVIET)


## Everyone of an enemy unit was seen in here.
static func enemy_area(on: Control, at: Vector2, around: float, left: float) -> void:
	on.draw_circle(at, around, Color(SOVIET, AREA * left))
	on.draw_arc(at, around, 0.0, TAU, 64, Color(SOVIET, left), 1.5, true)


static func box_of_an_enemy_unit(at: Vector2, unit: Dictionary) -> Rect2:
	var extent: Vector2 = ENEMY_UNITS[unit.size][1]
	return Rect2(at - extent / 2.0, extent)


## How much of its sign is left.
static func left_of(unit: Dictionary, now: int) -> float:
	return lerpf(1.0, FADED, clampf(float(now - unit.seen_at) / unit.lasts, 0.0, 1.0))


## The one of these enemy units whose sign is at this spot, or nothing. The ones further back are on top.
static func enemy_unit_at(units: Array[Dictionary], at: Vector2, spot: Callable) -> Dictionary:
	for index in range(units.size() - 1, -1, -1):
		if box_of_an_enemy_unit(spot.call(Vector2(units[index].at)), units[index]).has_point(at):
			return units[index]
	return {}


## Small ones come first, so that nothing hides a large one.
static func by_size(units: Array[Dictionary]) -> Array[Dictionary]:
	var sizes := ENEMY_UNITS.keys()
	var sorted := units.duplicate()
	sorted.sort_custom(func(one: Dictionary, other: Dictionary) -> bool: return sizes.find(one.size) < sizes.find(other.size))
	return sorted


static func lines_of_the_enemy(on: Control, sizes: Array[String]) -> Array[Dictionary]:
	var lines: Array[Dictionary] = []
	for its in sizes:
		var unit := {"size": its, "name": "", "men": 1}
		lines.append(line("Soviet " + its, func(at: Vector2) -> void: enemy_unit(on, at + Vector2(0.0, 5.0), 0.0, unit, 1.0), 0.65))
	lines.append(line("Seen in this area", func(at: Vector2) -> void: enemy_area(on, at, 12.0, 1.0)))
	return lines


## A steam engine with two wagons. It is hollow while it waits.
static func train(on: Control, at: Vector2, waits: bool) -> void:
	if not _is_near(on, at):
		return
	on.draw_rect(Rect2(at + Vector2(-19.0, -9.0), Vector2(38.0, 17.0)), PAPER)
	var parts: Array[Rect2] = [
		Rect2(-17.0, -4.0, 10.0, 7.0), Rect2(-6.0, -4.0, 10.0, 7.0), Rect2(5.0, -7.0, 5.0, 10.0), Rect2(10.0, -3.0, 7.0, 6.0),
	]
	for part in parts:
		part.position += at
		on.draw_rect(part, FINNISH, not waits, 1.5 if waits else -1.0)
	on.draw_rect(Rect2(at + Vector2(13.0, -7.0), Vector2(2.5, 4.0)), FINNISH)
	for wheel: float in [-15.0, -9.0, -4.0, 2.0, 7.0, 11.0, 15.0]:
		on.draw_circle(at + Vector2(wheel, 5.0), 2.0, FINNISH)


static func truck(on: Control, at: Vector2) -> void:
	if not _is_near(on, at):
		return
	on.draw_rect(Rect2(at + Vector2(-10.0, -7.0), Vector2(20.0, 14.0)), PAPER)
	on.draw_rect(Rect2(at + Vector2(-8.0, -5.0), Vector2(10.0, 7.0)), FINNISH)
	on.draw_colored_polygon([at + Vector2(3.0, -3.0), at + Vector2(6.0, -3.0), at + Vector2(8.5, 0.0), at + Vector2(8.5, 2.0), at + Vector2(3.0, 2.0)], FINNISH)
	for wheel: float in [-5.0, 5.5]:
		on.draw_circle(at + Vector2(wheel, 3.5), 2.5, INK)


## A horse that pulls a sled with a load.
static func sled(on: Control, at: Vector2) -> void:
	if not _is_near(on, at):
		return
	on.draw_rect(Rect2(at + Vector2(-14.0, -8.5), Vector2(28.0, 16.0)), PAPER)
	on.draw_rect(Rect2(at + Vector2(-11.0, -3.0), Vector2(9.0, 5.0)), FINNISH)
	on.draw_polyline([at + Vector2(-12.0, 5.0), at + Vector2(-2.0, 5.0), at + Vector2(0.5, 2.0), at + Vector2(3.0, 0.0)], INK, 1.5, true)
	for post: float in [-9.5, -4.0]:
		on.draw_line(at + Vector2(post, 2.0), at + Vector2(post, 5.0), INK, 1.5)
	on.draw_colored_polygon([
		at + Vector2(2.5, -2.5), at + Vector2(7.5, -2.5), at + Vector2(9.5, -7.0), at + Vector2(13.0, -4.5), at + Vector2(12.0, -3.0),
		at + Vector2(10.5, -3.5), at + Vector2(9.5, 1.5), at + Vector2(2.5, 1.5),
	], FINNISH)
	for leg: float in [3.3, 8.6]:
		on.draw_line(at + Vector2(leg, 1.0), at + Vector2(leg, 6.0), FINNISH, 1.6)


## A major Strategic Point is a star on a disc, and a minor one a dot, in the color of whoever holds it.
static func strategic_point(on: Control, at: Vector2, is_finnish: bool, is_major: bool) -> void:
	if not _is_near(on, at):
		return
	var color := FINNISH if is_finnish else SOVIET
	if not is_major:
		on.draw_circle(at, MINOR_POINT, PAPER)
		on.draw_circle(at, MINOR_POINT - 2.0, color)
		return
	on.draw_circle(at, MAJOR_POINT, PAPER)
	on.draw_circle(at, MAJOR_POINT - 2.0, color)
	var star: PackedVector2Array = []
	for corner in 10:
		star.append(at + Vector2.UP.rotated(corner * TAU / 10.0) * (9.5 if corner % 2 == 0 else 4.0))
	on.draw_colored_polygon(star, PAPER)


## What the name of a Strategic Point is followed by, such as in a tooltip.
static func kind_of_point(point: Dictionary) -> String:
	return "a major Strategic Point" if point.is_major else "a minor Strategic Point"


static func lines_of_the_points(sign: Callable) -> Array[Dictionary]:
	var lines: Array[Dictionary] = []
	for whose: String in ["Finnish", "Soviet"]:
		for kind: String in ["Major", "Minor"]:
			lines.append(line("%s point, %s" % [kind, whose], sign.bind(whose == "Finnish", kind == "Major"), 0.8))
	return lines


## Two men at work on a track, one with a pickaxe and one with a shovel.
static func repair_crew(on: Control, at: Vector2) -> void:
	if not _is_near(on, at):
		return
	on.draw_rect(Rect2(at + Vector2(-15.0, -13.0), Vector2(30.0, 25.0)), PAPER)
	on.draw_line(at + Vector2(-14.0, 9.0), at + Vector2(14.0, 9.0), INK, 2.0)
	for tie: float in [-11.0, -5.5, 0.0, 5.5, 11.0]:
		on.draw_line(at + Vector2(tie, 9.0), at + Vector2(tie, 12.0), INK, 2.0)
	for man: float in [-8.0, 8.5]:
		on.draw_circle(at + Vector2(man, -7.5), 2.5, FINNISH)
		on.draw_line(at + Vector2(man, -3.5), at + Vector2(man, 2.5), FINNISH, 4.0)
		for foot: float in [-2.5, 2.5]:
			on.draw_line(at + Vector2(man, 2.0), at + Vector2(man + foot, 8.0), FINNISH, 2.2)
	# The pickaxe is up in the air.
	on.draw_line(at + Vector2(-8.0, -2.5), at + Vector2(-3.0, -4.5), FINNISH, 2.2)
	on.draw_line(at + Vector2(-5.0, -2.0), at + Vector2(0.5, -9.5), INK, 1.8)
	on.draw_polyline([at + Vector2(-4.5, -11.0), at + Vector2(0.5, -9.5), at + Vector2(3.5, -5.5)], INK, 2.2, true)
	# The shovel is in the ground.
	on.draw_line(at + Vector2(8.5, -2.5), at + Vector2(4.0, 1.0), FINNISH, 2.2)
	on.draw_line(at + Vector2(6.0, -1.5), at + Vector2(2.0, 4.5), INK, 1.8)
	on.draw_line(at + Vector2(2.3, 4.0), at + Vector2(0.3, 7.0), INK, 4.0)


## The front of an engine on its rails, in a dark box.
static func station(on: Control, at: Vector2) -> void:
	if not _is_near(on, at):
		return
	var box := Rect2(at - Vector2(8.0, 8.0), Vector2(16.0, 16.0))
	on.draw_rect(box.grow(1.5), PAPER)
	on.draw_rect(box, INK)
	on.draw_rect(Rect2(at + Vector2(-4.5, -5.5), Vector2(9.0, 8.5)), PAPER)
	on.draw_rect(Rect2(at + Vector2(-3.0, -4.0), Vector2(6.0, 3.0)), INK)
	for lamp: float in [-2.5, 2.5]:
		on.draw_circle(at + Vector2(lamp, 1.2), 1.1, INK)
		on.draw_line(at + Vector2(lamp, 3.0), at + Vector2(lamp * 2.2, 6.5), PAPER, 1.5)


## Three shells in a blue box.
static func depot(on: Control, at: Vector2) -> void:
	if not _is_near(on, at):
		return
	var box := Rect2(at - Vector2(13.0, 10.0), Vector2(26.0, 20.0))
	on.draw_rect(box.grow(2.0), PAPER)
	on.draw_rect(box, FINNISH)
	for aside: float in [-7.0, 0.0, 7.0]:
		var foot := at + Vector2(aside, 7.0)
		on.draw_colored_polygon([
			foot + Vector2(-2.3, 0.0), foot + Vector2(-2.3, -8.5), foot + Vector2(0.0, -14.0), foot + Vector2(2.3, -8.5), foot + Vector2(2.3, 0.0),
		], PAPER)
		on.draw_line(foot + Vector2(-2.3, -2.5), foot + Vector2(2.3, -2.5), FINNISH, 1.0)


## A battleship from the side, with its bow to the left.
static func battleship(on: Control, at: Vector2) -> void:
	if not _is_near(on, at):
		return
	_shape(on, at, BATTLESHIP, SOVIET)
	for gun: float in [-10.0, 9.0]:
		on.draw_line(at + Vector2(gun, 0.0), at + Vector2(gun + signf(gun) * 7.0, -4.0), SOVIET, 2.0)


## An aircraft on two runways.
static func airfield(on: Control, at: Vector2, side: String) -> void:
	if not _is_near(on, at):
		return
	var fill := FINNISH if side == "finns" else SOVIET
	on.draw_circle(at, 14.0, PAPER)
	on.draw_circle(at, 12.5, fill)
	var its := Transform2D(0.0, Vector2.ONE * 0.85, 0.0, at) * FIGHTER
	on.draw_colored_polygon(its, PAPER)
	for aside: float in [-1.0, 1.0]:
		on.draw_line(at + Vector2(aside * 17.0, -9.0), at + Vector2(aside * 17.0, 9.0), PAPER, 6.0)
		on.draw_line(at + Vector2(aside * 17.0, -8.0), at + Vector2(aside * 17.0, 8.0), fill, 3.0)


## A wall with battlements and a long gun that looks over it.
static func fort(on: Control, at: Vector2) -> void:
	if not _is_near(on, at):
		return
	on.draw_line(at + Vector2(0.0, -7.0), at + Vector2(21.0, -15.0), PAPER, 7.0)
	var wall: PackedVector2Array = [Vector2(-15, 11), Vector2(-15, -7)]
	for left: float in [-15.0, -5.0, 5.0]:
		wall.append_array([Vector2(left, -9), Vector2(left + 5.0, -9), Vector2(left + 5.0, -4), Vector2(left + 10.0, -4)])
	wall.append_array([Vector2(15, -9), Vector2(15, 11)])
	_shape(on, at, wall, FINNISH)
	on.draw_line(at + Vector2(0.0, -7.0), at + Vector2(20.0, -14.5), FINNISH, 3.5)
	# An anchor, because its guns are there against ships.
	on.draw_arc(at + Vector2(0.0, -1.5), 1.6, 0.0, TAU, 12, PAPER, 1.2, true)
	on.draw_line(at, at + Vector2(0.0, 8.5), PAPER, 1.6)
	on.draw_line(at + Vector2(-3.0, 2.0), at + Vector2(3.0, 2.0), PAPER, 1.4)
	on.draw_arc(at + Vector2(0.0, 3.5), 5.0, PI * 0.1, PI * 0.9, 12, PAPER, 1.6, true)


## A line with teeth towards the south and the east, where the Soviets come from. A line that nobody holds
## has gaps.
static func trench(on: Control, course: PackedVector2Array, wide := 3.0, is_held := true) -> void:
	if is_held:
		on.draw_polyline(course, PAPER, wide + 3.0, true)
		on.draw_polyline(course, FINNISH, wide, true)
	# How far the next tooth is from the start of the leg.
	var next := TEETH_APART / 2.0
	for index in course.size() - 1:
		var from := course[index]
		var long := from.distance_to(course[index + 1])
		if long == 0.0:
			continue
		var along := (course[index + 1] - from) / long
		var out := along.orthogonal()
		if out.x + out.y < 0.0:
			out = -out
		while next < long:
			var foot := from + along * next
			if not is_held:
				on.draw_line(foot - along * 3.0, foot + along * 3.0, FINNISH, wide)
			on.draw_line(foot, foot + out * (wide / 2.0 + TOOTH), FINNISH, 2.0)
			next += TEETH_APART
		next -= long


## Writes what a line is called along it, in the middle of the longest stretch that can be seen and has none of
## these signs on it. The name is one of them from then on.
static func name_along(on: Control, course: PackedVector2Array, title: String, signs: Array[Rect2]) -> void:
	var font := on.get_theme_default_font()
	var text := title + " line"
	var wide := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, SMALL).x
	var room := Rect2(Vector2.ZERO, on.size)
	var seen := _longest_part_in_sight(course, room, signs)
	if seen.size() < 2:
		seen = _longest_part_in_sight(course, room, [])
	if seen.size() < 2 or seen.size() * STEP < wide * NAMED_FROM:
		return
	var middle := seen.size() / 2
	var reach := ceili(wide / 2.0 / STEP)
	var along := seen[mini(middle + reach, seen.size() - 1)] - seen[maxi(middle - reach, 0)]
	# It is read from the left to the right.
	if along.x < 0.0:
		along = -along
	on.draw_set_transform(seen[middle], along.angle())
	var plate := Rect2(-wide / 2.0 - 3.0, -SMALL - 8.0, wide + 6.0, SMALL + 3.0)
	signs.append(Transform2D(along.angle(), seen[middle]) * plate)
	on.draw_rect(plate, Color(PAPER, 0.8))
	on.draw_string(font, Vector2(-wide / 2.0, -8.5), text, HORIZONTAL_ALIGNMENT_LEFT, -1, SMALL, FINNISH)
	on.draw_set_transform(Vector2.ZERO)


## The longest stretch of a line inside this room and outside of these signs, as spots that are `STEP` pixels apart.
static func _longest_part_in_sight(course: PackedVector2Array, room: Rect2, signs: Array[Rect2]) -> PackedVector2Array:
	var longest := PackedVector2Array()
	var part := PackedVector2Array()
	# How far the next spot is from the start of the leg.
	var next := 0.0
	for index in course.size() - 1:
		var long := course[index].distance_to(course[index + 1])
		# From close by, most of a line is far outside the room.
		var nearest := (room.get_center() - course[index]).dot(course[index].direction_to(course[index + 1]))
		var skipped := ceilf((minf(nearest - room.size.length(), long) - next) / STEP)
		if skipped > 0.0:
			part.clear()
			next += skipped * STEP
		while next < long:
			if next > nearest + room.size.length():
				part.clear()
				next += floorf((long - next) / STEP) * STEP + STEP
				break
			var at := course[index].lerp(course[index + 1], next / long)
			if room.has_point(at) and not signs.any(func(box: Rect2) -> bool: return box.grow(SMALL).has_point(at)):
				part.append(at)
			else:
				part.clear()
			if part.size() > longest.size():
				longest = part.duplicate()
			next += STEP
		next -= long
	return longest


## What a railway or a road looks like on the picture of the Isthmus.
static func way(on: Control, from: Vector2, to: Vector2, kind: String) -> void:
	if kind == "road":
		on.draw_line(from, to, MapColors.of("road"), 3.0)
		return
	on.draw_line(from, to, MapColors.of("dark"), 6.0)
	if kind == "paved":
		on.draw_line(from, to, MapColors.of("paved"), 3.5)
	else:
		on.draw_dashed_line(from, to, MapColors.of("light"), 3.5, 6.0)


## Opens and closes the list.
static func button(action: Callable) -> Button:
	var key := InputEventKey.new()
	key.keycode = KEY_F8
	var made := Ui.tagged("Signs", "F8", action)
	made.toggle_mode = true
	made.tooltip_text = "What the signs on the map mean"
	made.shortcut = Shortcut.new()
	made.shortcut.events = [key]
	made.shortcut_in_tooltip = false
	return made


## How much room the list takes with so many lines, if no column is higher than this.
static func key_size(lines: int, high: float) -> Vector2:
	var most := maxi(1, int((high - GAP * 2.0) / SAMPLE.y))
	var columns := ceili(float(lines) / most)
	return Vector2(COLUMN * columns + GAP, ceili(float(lines) / columns) * SAMPLE.y + GAP * 2.0)


## Each line has a `text` and a `sign`, which draws it around a spot, so many `times` as large.
static func draw_key(on: Control, room: Rect2, lines: Array[Dictionary]) -> void:
	on.draw_rect(room, PAPER)
	on.draw_rect(room, INK, false, 1.0)
	var rows := roundi((room.size.y - GAP * 2.0) / SAMPLE.y)
	var font := on.get_theme_default_font()
	for index in lines.size():
		var corner := room.position + Vector2(GAP + index / rows * COLUMN, GAP + index % rows * SAMPLE.y)
		on.draw_set_transform(corner + SAMPLE / 2.0, 0.0, Vector2.ONE * lines[index].times)
		lines[index].sign.call(Vector2.ZERO)
		on.draw_set_transform(Vector2.ZERO)
		on.draw_string(font, corner + Vector2(SAMPLE.x + 8.0, SAMPLE.y / 2.0 + SMALL * 0.4), lines[index].text, HORIZONTAL_ALIGNMENT_LEFT, -1, SMALL, INK)


static func line(text: String, sign: Callable, times := 0.85) -> Dictionary:
	return {"text": text, "sign": sign, "times": times}


## Two sides of a hill in the woods.
static func _slopes(on: Control, at: Vector2) -> void:
	var woods := MapColors.of("woods")
	var half := Vector2(COVER.x / 2.0, COVER.y)
	on.draw_rect(Rect2(at - COVER / 2.0, half), woods.lightened(0.35))
	on.draw_rect(Rect2(at - Vector2(0.0, COVER.y / 2.0), half), woods.darkened(0.35))


static func cover(on: Control, text: String, color: Color) -> Dictionary:
	return line(text, func(at: Vector2) -> void: on.draw_rect(Rect2(at - COVER / 2.0, COVER), color), 1.0)


## The colors of the ground, on every map.
static func lines_of_the_covers(on: Control) -> Array[Dictionary]:
	var lines: Array[Dictionary] = []
	for its: Array in [["woods", "Woods"], ["open", "Open ground"], ["swamp", "Swamp"], ["village", "Village or town"]]:
		lines.append(cover(on, its[1], MapColors.of(its[0])))
	return lines


## What the picture of the Isthmus itself shows.
static func lines_of_the_ground(on: Control) -> Array[Dictionary]:
	var left := Vector2(-SAMPLE.x / 2.0, 0.0)
	var lines := lines_of_the_covers(on)
	var waters := ["Water", "Ice that bears men", "Ice that bears tanks"]
	for bears in waters.size():
		lines.append(cover(on, waters[bears], MapColors.WATERS[bears]))
	lines.append(line("Hills", func(at: Vector2) -> void: _slopes(on, at), 1.0))
	for kind: Array in [["paved", "Paved road"], ["road", "Dirt road"], ["railway", "Railway"]]:
		lines.append(line(kind[1], func(at: Vector2) -> void: way(on, at + left, at - left, kind[0])))
	lines.append(line("Trench", func(at: Vector2) -> void: trench(on, [at + left, at - left])))
	lines.append(line("Railway station", func(at: Vector2) -> void: station(on, at)))
	lines.append(line("Airfield", func(at: Vector2) -> void: airfield(on, at, "finns"), 0.75))
	return lines
