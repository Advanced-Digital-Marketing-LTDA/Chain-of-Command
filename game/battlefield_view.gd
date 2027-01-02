class_name BattlefieldView
extends Node3D
## The ground of the sector and everyone on it. Only the pieces around the camera are loaded, and more
## are as it moves on.

const CHOSEN := Color(1.0, 0.75, 0.2)
const WIRE := Color(0.12, 0.1, 0.1)
const CUT := Color(0.9, 0.1, 0.1)

## Pieces of ground this close to where the camera looks are there at once, in metres. Those up to
## `LOADS_WITHIN` come one by one once the war has begun, and go again beyond `KEEPS_WITHIN`.
const AT_ONCE_WITHIN := 160.0
const LOADS_WITHIN := 500.0
const KEEPS_WITHIN := 700.0
## Other platoons, Soviets and the dead are drawn this close to it.
const PEOPLE_WITHIN := 600.0
## Barbed wire is built this close to it.
## Aircraft are drawn this close to someone's eyes, and this close to where a camera above looks. That camera
## sees only those that are drawn below it, so none is higher then, in metres.
const AIRCRAFT_WITHIN := 3000.0
const AIRCRAFT_FROM_ABOVE := 800.0
const BELOW_THE_CAMERA := 60.0
const WIRE_WITHIN := 560.0
## Snow beyond the pieces that are loaded.
const SNOW_REACHES := 2400.0
## It lies this deep, in metres, so that it doesn't fill what is dug.
const BELOW_ALL_HOLES := 1.5
## Trees this close to someone's eyes have all their branches. From above, all of them do.
const BRANCHES_WITHIN := 300.0
const FROM_ABOVE := 2000.0
## Numbers for each copy in a buffer.
const PLACE := 12
const KINDS: Array[String] = ["finn", "soviet", "runner", "leader"]

## The nearby and the distant model of each kind of tree, spruces first.
var _tree_models: Array[Mesh] = [Models.tree("spruce"), Models.tree("spruce_far"), Models.tree("pine"), Models.tree("pine_far")]
var _branches_within := BRANCHES_WITHIN
var _wire := MeshInstance3D.new()
var _cuts := MultiMeshInstance3D.new()
var _bursts := ShellBursts.new()
var _gunfire := Gunfire.new()
var _house_fires := HouseFires.new()
var _people: Dictionary[String, Men] = {}
var _tank_guns := MultiMeshInstance3D.new()
var _trucks: Dictionary[String, MultiMeshInstance3D] = {"finns": MultiMeshInstance3D.new(), "soviets": MultiMeshInstance3D.new()}
var _sleds: Dictionary[String, MultiMeshInstance3D] = {"finns": MultiMeshInstance3D.new(), "soviets": MultiMeshInstance3D.new()}
## The aircraft by side and whether they are bombers.
var _aircraft: Dictionary[Array, MultiMeshInstance3D] = {
	["finns", true]: MultiMeshInstance3D.new(), ["finns", false]: MultiMeshInstance3D.new(), ["soviets", true]: MultiMeshInstance3D.new(),
}
var _bombs := MultiMeshInstance3D.new()
## Where the engines run that can be heard, by what they drive.
var engines: Dictionary[String, PackedVector3Array] = {"tank": PackedVector3Array(), "truck": PackedVector3Array(), "plane": PackedVector3Array()}
## What was fired and what has burst, as the war gave it last.
var gunfire := PackedFloat32Array()
var bursts := PackedVector4Array()
## How far men see now, in metres.
var sight := INF
## The hulls and turrets of the tanks that run and of the wrecks: whether it is a T-28, a turret and a wreck.
var _tanks: Dictionary[Array, MultiMeshInstance3D] = {}
var _blood := MultiMeshInstance3D.new()
var _foxholes := Foxholes.new()
## The pieces of ground that are loaded, by their south-western corners on the map.
var _pieces: Dictionary[Vector2i, MeshInstance3D] = {}
## The trenches and the houses of Summa.
var _still := Node3D.new()
var _strongpoints: Array[Transform3D] = []
var _widths: PackedFloat32Array = []
## Whoever looks at the Isthmus and the ground around them, or nothing in Summa.
var walk: IsthmusWalk
var _isthmus: IsthmusGround
## The minute of the war whose fieldworks are drawn on the Isthmus.
var _works_of := -1
## The barbed wire in front of the strongpoints around, and the gaps it is drawn with.
var _barbed_wire: Dictionary[int, Node3D] = {}
var _gaps_drawn: Dictionary = {}

@onready var _ground: MeshInstance3D = $Ground
@onready var _trees: Node3D = $Trees
@onready var _craters: MultiMeshInstance3D = $Craters
@onready var _tank_parts: Node3D = $Tanks
@onready var _bunkers: MultiMeshInstance3D = $Bunkers
@onready var _ruins: MultiMeshInstance3D = $Ruins
@onready var _chosen: MultiMeshInstance3D = $Chosen


func _ready() -> void:
	_craters.multimesh = _many(Models.mesh("crater"))
	for kind in KINDS:
		_people[kind] = Men.new(kind)
		add_child(_people[kind])
	_tank_guns.multimesh = _many(Models.mesh("tank_gun"))
	for side in _trucks:
		_trucks[side].multimesh = _many(Models.mesh("truck_white" if side == "finns" else "truck_green"))
		add_child(_trucks[side])
		_sleds[side].multimesh = _many(Models.mesh("sled_finnish" if side == "finns" else "sled_soviet"))
		add_child(_sleds[side])
	for kind: Array in _aircraft:
		_aircraft[kind].multimesh = _many(Models.in_the_sky("%s_%s" % ["bomber" if kind[1] else "fighter", "finnish" if kind[0] == "finns" else "soviet"]))
		add_child(_aircraft[kind])
	_bombs.multimesh = _many(Models.in_the_sky("bomb"))
	add_child(_bombs)
	for medium: bool in [false, true]:
		for turret: bool in [false, true]:
			for wreck: bool in [false, true]:
				var model := "%s_%s%s" % ["t28" if medium else "t26", "turret" if turret else "hull", "_wreck" if wreck else ""]
				var part := MultiMeshInstance3D.new()
				part.multimesh = _many(Models.mesh(model))
				_tanks[[medium, turret, wreck]] = part
				_tank_parts.add_child(part)
	_bunkers.multimesh = _many(Models.mesh("bunker"))
	_ruins.multimesh = _many(Models.mesh("ruin"))
	_chosen.multimesh = _many(_ring(CHOSEN, 0.75))
	_cuts.multimesh = _many(_ring(CUT, 3.0))
	_blood.multimesh = _many(Models.mesh("blood"))
	_blood.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_wire.mesh = ImmediateMesh.new()
	_wire.material_override = _glowing(WIRE)
	for shown: Node3D in [_wire, _cuts, _bursts, _gunfire, _house_fires, _tank_guns, _blood, _foxholes]:
		add_child(shown)
	var ground := PlaneMesh.new()
	ground.size = Vector2.ONE * SNOW_REACHES
	_ground.mesh = ground
	add_child(_still)


## Shows the ground of this war, which has to be the one that is drawn.
func begin(war: WarSession) -> void:
	var is_the_isthmus := war.division() >= 0
	_ground.visible = not is_the_isthmus
	if is_the_isthmus:
		_begin_on_the_isthmus(war)
	elif walk != null or _still.get_child_count() == 0:
		_begin_in_summa()
	for wire: Node3D in _barbed_wire.values():
		wire.queue_free()
	_barbed_wire.clear()
	_strongpoints = war.strongpoints()
	_widths = war.strongpoint_widths()


func _begin_in_summa() -> void:
	if walk != null:
		_isthmus.queue_free()
		_isthmus = null
		walk = null
		_house_fires.show_fires([], Vector2.ZERO, 0.0)
	for corners: PackedVector2Array in WarSession.terrain().trenches:
		for piece in WorksMesh.build_trench(corners):
			var trench := MeshInstance3D.new()
			trench.mesh = piece
			_still.add_child(trench)
	var house := Models.mesh("house")
	# Each one by itself, so that those out of sight aren't drawn.
	for place in WarSession.house_transforms():
		var one := MeshInstance3D.new()
		one.mesh = house
		one.transform = place
		_still.add_child(one)


func _begin_on_the_isthmus(war: WarSession) -> void:
	if walk == null:
		for still: Node3D in _still.get_children() + _pieces.values():
			still.queue_free()
		_pieces.clear()
		walk = IsthmusWalk.start(war.player_place())
		_isthmus = IsthmusGround.new(walk)
		add_child(_isthmus)
	walk.stand_at(war.player_place())
	_isthmus.come_closer()
	WarSession.measure_from(walk.measured_from())
	var fields: PackedVector2Array = []
	for part in war.strongpoints():
		fields.append(WarSession.place_under(Vector2(part.origin.x, part.origin.z)))
	_isthmus.leave_to_others(fields)
	_works_of = -1
	_show_fieldworks(war)
	_isthmus.load_everything_around(walk.place())


## Numbers far from zero are too coarse to draw with, so on the Isthmus everything is measured from somewhere
## near what is looked at, by its x and z. Returns how far everything has to move for that.
func come_closer(war: WarSession, looked_at: Vector2) -> Vector2:
	if walk == null:
		return Vector2.ZERO
	var from := walk.measured_from()
	walk.stand_at(WarSession.place_under(looked_at))
	if not _isthmus.come_closer():
		return Vector2.ZERO
	var by := walk.measured_from() - from
	WarSession.measure_from(walk.measured_from())
	_strongpoints = war.strongpoints()
	var moves := Vector2(by.x, -by.y)
	for wire: Node3D in _barbed_wire.values():
		wire.position += Vector3(moves.x, 0.0, moves.y)
	return moves


## How light smoke is at this time of the day.
func light_up(light: Color, haze: Vector2) -> void:
	_bursts.light_up(light, haze)
	_gunfire.light_up(light, haze)
	_house_fires.light_up(light, haze)


## Loads the ground around a place that the camera looks at, by its x and z.
func show_ground(around: Vector2) -> void:
	if walk != null:
		_isthmus.load_around(WarSession.place_under(around))
		return
	_ground.position = Vector3(around.x, -BELOW_ALL_HOLES, around.y)
	var here := Vector2(-around.x, around.y)
	for corner in _pieces.keys():
		if _from_piece(corner, here) > KEEPS_WITHIN:
			_pieces[corner].queue_free()
			_pieces.erase(corner)
	var at_once := LOADS_WITHIN if _pieces.is_empty() else AT_ONCE_WITHIN
	var next := Vector2i.MAX
	var closest := LOADS_WITHIN
	var size := Vector2i(WarSession.map_bounds().size)
	var first := Vector2i(((here - Vector2.ONE * LOADS_WITHIN) / LandMesh.SIDE).floor()).max(Vector2i.ZERO)
	var last := Vector2i(((here + Vector2.ONE * LOADS_WITHIN) / LandMesh.SIDE).floor()).min(size / LandMesh.SIDE - Vector2i.ONE)
	for column in range(first.x, last.x + 1):
		for row in range(first.y, last.y + 1):
			var corner := Vector2i(column, row) * LandMesh.SIDE
			if corner in _pieces:
				continue
			var far := _from_piece(corner, here)
			if far <= at_once:
				_load_piece(corner)
			elif far < closest:
				closest = far
				next = corner
	if next != Vector2i.MAX:
		_load_piece(next)


## What changes only now and then around this place: what was dug, built, destroyed or left behind.
func show_still(war: WarSession, around: Vector2) -> void:
	if walk != null:
		_show_fieldworks(war)
	_show_barbed_wire(war.gaps(), around)
	_draw_lines(_wire, war.wire(), 0.6)
	_fill(_craters.multimesh, war.craters(around, PEOPLE_WITHIN))
	_place(_bunkers.multimesh, war.bunker_transforms(false))
	_place(_ruins.multimesh, war.bunker_transforms(true))
	_place(_tank_guns.multimesh, war.tank_gun_transforms(false))
	_fill(_blood.multimesh, war.blood(around, PEOPLE_WITHIN))
	_foxholes.show_holes(war.foxholes(around, Foxholes.WITHIN), _pieces_near(around))
	var cuts: Array[Transform3D] = []
	for cut in war.wire_cuts():
		cuts.append(Transform3D(Basis.IDENTITY, _on_the_ground(Vector3(cut.x, 0.0, cut.y), 0.4)))
	_place(_cuts.multimesh, cuts)


## Everyone who moves, for a camera that shows this many metres. In first person the player isn't there to
## see, and neither are the rings around their squads.
func show_moving(war: WarSession, chosen_squads: Array[int], around: Vector2, shown: float, in_first_person: bool) -> void:
	_show_branches(BRANCHES_WITHIN if in_first_person else FROM_ABOVE)
	show_ground(around)
	if walk != null:
		_house_fires.show_fires(_isthmus.burning_houses(), around, war.seconds())
	bursts = war.bursts()
	_bursts.show_bursts(bursts)
	for engine in engines:
		engines[engine].clear()
	for part in _tanks:
		var tanks := war.tank_parts(part[0], part[1], part[2], around, PEOPLE_WITHIN)
		_fill(_tanks[part].multimesh, tanks)
		if not part[1] and not part[2]:
			engines["tank"].append_array(_places(tanks))
	for side in _trucks:
		var trucks := war.trucks(side, around, PEOPLE_WITHIN)
		_fill(_trucks[side].multimesh, trucks)
		engines["truck"].append_array(_places(trucks))
		_fill(_sleds[side].multimesh, war.sleds(side, around, PEOPLE_WITHIN))
	var within := AIRCRAFT_WITHIN if in_first_person else AIRCRAFT_FROM_ABOVE
	var highest := INF if in_first_person else BELOW_THE_CAMERA
	for kind: Array in _aircraft:
		var aircraft := war.aircraft(kind[0], kind[1], around, within, highest)
		_fill(_aircraft[kind].multimesh, aircraft)
		engines["plane"].append_array(_places(aircraft))
	_fill(_bombs.multimesh, war.falling_bombs(around, within, highest))
	var close := maxf(Men.DETAILED_WITHIN, minf(shown, 2.0 * Men.DETAILED_WITHIN))
	for kind in KINDS:
		_people[kind].show_men(_who_is_seen(war, kind, around, [0.0, close], in_first_person), _who_is_seen(war, kind, around, [close, PEOPLE_WITHIN], in_first_person), war.seconds())
	_people["leader"].visible = not (in_first_person and war.post() == "platoon_leader")
	var chosen: Array[Transform3D] = []
	for squad: int in [] if in_first_person else chosen_squads:
		for man in war.squad_transforms(squad):
			chosen.append(Transform3D(Basis.IDENTITY, _on_the_ground(man.origin, 0.1)))
	_place(_chosen.multimesh, chosen)
	gunfire = war.gunfire(around, PEOPLE_WITHIN, in_first_person)
	_gunfire.show_shots(gunfire, war.landings(around, PEOPLE_WITHIN), shown)


## Nobody digs or burns anything faster than from one minute to the next.
func _show_fieldworks(war: WarSession) -> void:
	var minute := WarText.minute(war.unix_time())
	if minute != _works_of:
		_works_of = minute
		_isthmus.show_fieldworks(war.fieldworks())


## The pieces of ground where holes can show, and where their north-western corners are drawn.
func _pieces_near(around: Vector2) -> Dictionary[MeshInstance3D, Vector2]:
	if walk != null:
		return _isthmus.pieces_near(WarSession.place_under(around), Foxholes.WITHIN)
	var near: Dictionary[MeshInstance3D, Vector2] = {}
	for corner in _pieces:
		if _from_piece(corner, Vector2(-around.x, around.y)) < Foxholes.WITHIN + LandMesh.SIDE:
			near[_pieces[corner]] = Vector2(-corner.x, corner.y + LandMesh.SIDE)
	return near


## How far a place on the map is from the middle of a piece.
func _from_piece(corner: Vector2i, here: Vector2) -> float:
	return here.distance_to(Vector2(corner) + Vector2.ONE * LandMesh.SIDE / 2.0)


func _load_piece(corner: Vector2i) -> void:
	var piece := MeshInstance3D.new()
	piece.mesh = LandMesh.build(corner)
	piece.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	for index in _tree_models.size():
		var trees := MultiMeshInstance3D.new()
		trees.multimesh = _many(_tree_models[index])
		_fill(trees.multimesh, WarSession.trees(corner, LandMesh.SIDE, index >= 2))
		_limit(trees, _is_distant(index))
		piece.add_child(trees)
	_pieces[corner] = piece
	_trees.add_child(piece)


func _is_distant(tree_model: int) -> bool:
	return tree_model % 2 == 1


## Every tree is there twice, and only one of them is drawn, by how far off it is.
func _limit(trees: MultiMeshInstance3D, is_distant: bool) -> void:
	if is_distant:
		trees.visibility_range_begin = _branches_within
	else:
		trees.visibility_range_end = _branches_within


func _show_branches(within: float) -> void:
	if within == _branches_within:
		return
	_branches_within = within
	if _isthmus != null:
		_isthmus.branches_within = within
	for piece: MeshInstance3D in _pieces.values():
		for index in _tree_models.size():
			_limit(piece.get_child(index) as MultiMeshInstance3D, _is_distant(index))


## Builds the barbed wire of the strongpoints that come close, and again where tanks have driven over it.
func _show_barbed_wire(gaps: Dictionary, around: Vector2) -> void:
	for index in _strongpoints.size():
		var middle := _strongpoints[index].origin
		var is_near := Vector2(middle.x, middle.z).distance_to(around) < WIRE_WITHIN
		var its_gaps: PackedFloat32Array = gaps.get(index, PackedFloat32Array())
		if index in _barbed_wire and (not is_near or its_gaps != _gaps_drawn[index]):
			_barbed_wire[index].queue_free()
			_barbed_wire.erase(index)
		if is_near and index not in _barbed_wire:
			_gaps_drawn[index] = its_gaps
			_barbed_wire[index] = _build_barbed_wire(_strongpoints[index], _widths[index], its_gaps)
			add_child(_barbed_wire[index])


func _build_barbed_wire(part: Transform3D, width: float, gaps: PackedFloat32Array) -> Node3D:
	var posts := MeshInstance3D.new()
	posts.mesh = WorksMesh.build_posts(part, width, gaps)
	var strands := MeshInstance3D.new()
	strands.mesh = ImmediateMesh.new()
	strands.material_override = _wire.material_override
	var ends: PackedVector2Array = []
	for end in WorksMesh.strands(width, gaps):
		var place := WorksMesh.drawn(part, end, 0.0)
		ends.append(Vector2(place.x, place.z))
	_draw_lines(strands, ends, 0.8)
	posts.add_child(strands)
	return posts


## Draws a line between each pair of points, this high above the ground.
func _draw_lines(on: MeshInstance3D, ends: PackedVector2Array, height: float) -> void:
	var lines := on.mesh as ImmediateMesh
	lines.clear_surfaces()
	if ends.is_empty():
		return
	lines.surface_begin(Mesh.PRIMITIVE_LINES)
	for end in ends:
		lines.surface_add_vertex(_on_the_ground(Vector3(end.x, 0.0, end.y), height))
	lines.surface_end()


func _on_the_ground(at: Vector3, above: float) -> Vector3:
	return Vector3(at.x, WarSession.ground_height(Vector2(at.x, at.z)) + above, at.z)


func _ring(color: Color, radius: float) -> TorusMesh:
	var ring := TorusMesh.new()
	ring.inner_radius = radius * 0.8
	ring.outer_radius = radius
	ring.rings = 16
	ring.ring_segments = 4
	ring.material = _glowing(color)
	return ring


func _glowing(color: Color) -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.albedo_color = color
	return material


func _many(mesh: Mesh) -> MultiMesh:
	var copies := MultiMesh.new()
	copies.transform_format = MultiMesh.TRANSFORM_3D
	copies.mesh = mesh
	return copies


func _place(copies: MultiMesh, transforms: Array[Transform3D]) -> void:
	if copies.instance_count != transforms.size():
		copies.instance_count = transforms.size()
	for index in transforms.size():
		copies.set_instance_transform(index, transforms[index])


## The same with all of them at once.
func _fill(copies: MultiMesh, buffer: PackedFloat32Array) -> void:
	copies.instance_count = buffer.size() / PLACE
	if not buffer.is_empty():
		copies.buffer = buffer


## From above, the dark hides the Soviets whom no Finn sees. In first person, the haze hides them.
func _who_is_seen(war: WarSession, kind: String, around: Vector2, away: Array[float], in_first_person: bool) -> PackedFloat32Array:
	if kind == "soviet" and not in_first_person and sight < Daylight.SEES_BY_DAY:
		return war.soviets_seen(around, away[0], away[1], sight)
	return war.people(kind, around, away[0], away[1])


## Where the copies in this buffer are.
func _places(buffer: PackedFloat32Array) -> PackedVector3Array:
	var places := PackedVector3Array()
	for row in range(0, buffer.size(), PLACE):
		places.append(Vector3(buffer[row + 3], buffer[row + 7], buffer[row + 11]))
	return places
