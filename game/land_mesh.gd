class_name LandMesh
## Everything on the ground of the whole sector that isn't snow or a tree: fields, bogs, ice, rivers,
## roads and houses. It is measured in metres with north towards +z and east towards -x.

const COLORS: Dictionary[String, Color] = {
	"open": Color(0.93, 0.95, 0.98),
	"swamp": Color(0.72, 0.75, 0.7),
	"ice": Color(0.62, 0.76, 0.88),
	"village": Color(0.84, 0.83, 0.82),
}
const ROAD := Color(0.6, 0.55, 0.5)
const RIVER := Color(0.55, 0.7, 0.85)
const LOG := Color(0.42, 0.28, 0.2)
const ROOF := Color(0.86, 0.9, 0.96)
const HOUSES_APART := 45
## Nobody lives this close to a trench, in metres.
const CLEARED := 130.0


static func build() -> ArrayMesh:
	var terrain := WarSession.terrain()
	var surface := LowPoly.begin()
	for area: Dictionary in terrain.areas:
		_add_area(surface, area.corners, COLORS[area.ground])
	for river: PackedVector2Array in terrain.rivers:
		_add_strip(surface, river, 5.0, -0.04, RIVER)
	for road: PackedVector2Array in terrain.roads:
		_add_strip(surface, road, 3.0, -0.02, ROAD)
	for area: Dictionary in terrain.areas:
		if area.ground == "village":
			_add_houses(surface, area.corners, terrain.trenches)
	return LowPoly.finish(surface)


static func _add_area(surface: SurfaceTool, corners: PackedVector2Array, color: Color) -> void:
	for corner in Geometry2D.triangulate_polygon(corners).size() / 3:
		var triangle := Geometry2D.triangulate_polygon(corners).slice(corner * 3, corner * 3 + 3)
		_add_triangle(surface, corners[triangle[0]], corners[triangle[1]], corners[triangle[2]], -0.06, color)


static func _add_strip(surface: SurfaceTool, line: PackedVector2Array, half_width: float, height: float, color: Color) -> void:
	for index in line.size() - 1:
		var along := line[index].direction_to(line[index + 1]) * half_width
		var from := line[index] - along * 0.5
		var to := line[index + 1] + along * 0.5
		var aside := along.orthogonal()
		_add_triangle(surface, from - aside, from + aside, to - aside, height, color)
		_add_triangle(surface, from + aside, to + aside, to - aside, height, color)


## Always seen from above, whichever way round its corners come.
static func _add_triangle(surface: SurfaceTool, a: Vector2, b: Vector2, c: Vector2, height: float, color: Color) -> void:
	surface.set_color(color)
	var corners: Array[Vector2] = [a, b, c]
	if (b - a).cross(c - a) > 0.0:
		corners.reverse()
	for corner in corners:
		surface.add_vertex(Vector3(-corner.x, height, corner.y))


static func _add_houses(surface: SurfaceTool, corners: PackedVector2Array, trenches: Array) -> void:
	var moved := RandomNumberGenerator.new()
	moved.seed = 1939
	var first := corners[0]
	var last := corners[0]
	for corner in corners:
		first = first.min(corner)
		last = last.max(corner)
	for east in range(int(first.x), int(last.x), HOUSES_APART):
		for north in range(int(first.y), int(last.y), HOUSES_APART):
			var at := Vector2(east + moved.randf_range(-12.0, 12.0), north + moved.randf_range(-12.0, 12.0))
			if Geometry2D.is_point_in_polygon(at, corners) and not _is_near(at, trenches):
				LowPoly.add_box(surface, Vector3(-at.x, 1.5, at.y), Vector3(7.0, 3.0, 5.0), LOG)
				LowPoly.add_box(surface, Vector3(-at.x, 3.3, at.y), Vector3(8.0, 0.6, 6.0), ROOF)


static func _is_near(at: Vector2, lines: Array) -> bool:
	for line: PackedVector2Array in lines:
		for index in line.size() - 1:
			if Geometry2D.get_closest_point_to_segment(at, line[index], line[index + 1]).distance_to(at) < CLEARED:
				return true
	return false
