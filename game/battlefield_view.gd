class_name BattlefieldView
extends Node3D
## The ground of the sector and everyone on it. Only the pieces around the camera are loaded, and more
## are as it moves on.

const CHOSEN := Color(1.0, 0.75, 0.2)
const WIRE := Color(0.12, 0.1, 0.1)
const CUT := Color(0.9, 0.1, 0.1)
const BLOOD := Color(0.42, 0.06, 0.06)

## Pieces of ground this close to where the camera looks are there at once, in metres. Those up to
## `LOADS_WITHIN` come one by one, and go again beyond `KEEPS_WITHIN`.
const AT_ONCE_WITHIN := 160.0
const LOADS_WITHIN := 500.0
const KEEPS_WITHIN := 700.0
## Other platoons, Soviets and the dead are drawn this close to it.
const PEOPLE_WITHIN := 600.0
## Barbed wire is built this close to it.
const WIRE_WITHIN := 560.0
## Snow beyond the pieces that are loaded.
const SNOW_REACHES := 2400.0

var _spruce := SpruceMesh.build()
var _wire := MeshInstance3D.new()
var _cuts := MultiMeshInstance3D.new()
var _bursts := ShellBursts.new()
var _other_finns := MultiMeshInstance3D.new()
var _other_soviets := MultiMeshInstance3D.new()
var _gunfire := Gunfire.new()
var _runners := MultiMeshInstance3D.new()
var _tank_guns := MultiMeshInstance3D.new()
var _trucks: Dictionary[String, MultiMeshInstance3D] = {"finns": MultiMeshInstance3D.new(), "soviets": MultiMeshInstance3D.new()}
## The hulls and turrets of the tanks that run and of the wrecks, by what `TankMesh.build` needs.
var _tanks: Dictionary[Array, MultiMeshInstance3D] = {}
var _other_dead_finns := MultiMeshInstance3D.new()
var _other_dead_soviets := MultiMeshInstance3D.new()
var _blood := MultiMeshInstance3D.new()
## The pieces of ground that are loaded, by their south-western corners on the map.
var _pieces: Dictionary[Vector2i, MeshInstance3D] = {}
var _strongpoints := WarSession.strongpoints()
var _widths := WarSession.strongpoint_widths()
## The barbed wire in front of the strongpoints around, and the gaps it is drawn with.
var _barbed_wire: Dictionary[int, Node3D] = {}
var _gaps_drawn: Dictionary = {}

@onready var _ground: MeshInstance3D = $Ground
@onready var _trees: Node3D = $Trees
@onready var _craters: MultiMeshInstance3D = $Craters
@onready var _finns: MultiMeshInstance3D = $Finns
@onready var _soviets: MultiMeshInstance3D = $Soviets
@onready var _leader: MultiMeshInstance3D = $Leader
@onready var _fallen_finns: MultiMeshInstance3D = $FallenFinns
@onready var _fallen_soviets: MultiMeshInstance3D = $FallenSoviets
@onready var _tank_parts: Node3D = $Tanks
@onready var _bunkers: MultiMeshInstance3D = $Bunkers
@onready var _ruins: MultiMeshInstance3D = $Ruins
@onready var _chosen: MultiMeshInstance3D = $Chosen


func _ready() -> void:
	_craters.multimesh = _many(CraterMesh.build())
	var finn := ManMesh.build(ManMesh.SNOWSUIT, ManMesh.SNOWSUIT)
	var soviet := ManMesh.build(ManMesh.GREATCOAT, ManMesh.HELMET)
	for finns: MultiMeshInstance3D in [_finns, _fallen_finns, _other_finns, _other_dead_finns]:
		finns.multimesh = _many(finn)
	for soviets: MultiMeshInstance3D in [_soviets, _fallen_soviets, _other_soviets, _other_dead_soviets]:
		soviets.multimesh = _many(soviet)
	_tank_guns.multimesh = _many(WorksMesh.build_tank_gun())
	for side in _trucks:
		_trucks[side].multimesh = _many(TruckMesh.build(side == "finns"))
		add_child(_trucks[side])
	_runners.multimesh = _many(ManMesh.build(ManMesh.SNOWSUIT, ManMesh.SNOWSUIT, true))
	_leader.multimesh = _many(ManMesh.build(ManMesh.SNOWSUIT, ManMesh.LEADER_HAT))
	for medium: bool in [false, true]:
		for turret: bool in [false, true]:
			for wreck: bool in [false, true]:
				var part := MultiMeshInstance3D.new()
				part.multimesh = _many(TankMesh.build(medium, turret, wreck))
				_tanks[[medium, turret, wreck]] = part
				_tank_parts.add_child(part)
	_bunkers.multimesh = _many(WorksMesh.build_bunker())
	_ruins.multimesh = _many(WorksMesh.build_ruin())
	_chosen.multimesh = _many(_ring(CHOSEN, 0.75))
	_cuts.multimesh = _many(_ring(CUT, 3.0))
	_blood.multimesh = _many(_stain())
	_wire.mesh = ImmediateMesh.new()
	_wire.material_override = _glowing(WIRE)
	for shown: Node3D in [_wire, _cuts, _bursts, _other_finns, _other_soviets, _gunfire, _runners, _tank_guns, _other_dead_finns, _other_dead_soviets, _blood]:
		add_child(shown)
	var ground := PlaneMesh.new()
	ground.size = Vector2.ONE * SNOW_REACHES
	_ground.mesh = ground
	for corners: PackedVector2Array in WarSession.terrain().trenches:
		var trench := MeshInstance3D.new()
		trench.mesh = WorksMesh.build_trench(corners)
		add_child(trench)
	var houses := MultiMeshInstance3D.new()
	houses.multimesh = _many(WorksMesh.build_house())
	_place(houses.multimesh, WarSession.house_transforms())
	add_child(houses)


## Loads the ground around a place that the camera looks at, by its x and z.
func show_ground(around: Vector2) -> void:
	_ground.position = Vector3(around.x, -0.3, around.y)
	var here := Vector2(-around.x, around.y)
	for corner in _pieces.keys():
		if _from_piece(corner, here) > KEEPS_WITHIN:
			_pieces[corner].queue_free()
			_pieces.erase(corner)
	var next := Vector2i.MAX
	var closest := LOADS_WITHIN
	var size: Vector2i = WarSession.map_size()
	var first := Vector2i(((here - Vector2.ONE * LOADS_WITHIN) / LandMesh.SIDE).floor()).max(Vector2i.ZERO)
	var last := Vector2i(((here + Vector2.ONE * LOADS_WITHIN) / LandMesh.SIDE).floor()).min(size / LandMesh.SIDE - Vector2i.ONE)
	for column in range(first.x, last.x + 1):
		for row in range(first.y, last.y + 1):
			var corner := Vector2i(column, row) * LandMesh.SIDE
			if corner in _pieces:
				continue
			var far := _from_piece(corner, here)
			if far <= AT_ONCE_WITHIN:
				_load_piece(corner)
			elif far < closest:
				closest = far
				next = corner
	if next != Vector2i.MAX:
		_load_piece(next)


## Everyone who moves, for a camera that shows this many metres. In first person the player isn't there to
## see, and neither are the rings around their squads.
func show_moving(war: WarSession, chosen_squads: Array[int], around: Vector2, shown: float, in_first_person: bool) -> void:
	show_ground(around)
	_show_barbed_wire(war.gaps(), around)
	_draw_lines(_wire, war.wire(), 0.6)
	_place(_craters.multimesh, war.crater_transforms())
	_bursts.show_bursts(war.bursts())
	for part in _tanks:
		_fill(_tanks[part].multimesh, war.tank_parts(part[0], part[1], part[2], around, PEOPLE_WITHIN))
	for side in _trucks:
		_fill(_trucks[side].multimesh, war.trucks(side, around, PEOPLE_WITHIN))
	_place(_bunkers.multimesh, war.bunker_transforms(false))
	_place(_ruins.multimesh, war.bunker_transforms(true))
	_place(_tank_guns.multimesh, war.tank_gun_transforms(false))
	var finns := war.fighter_transforms("finns", false)
	finns.append_array(war.fighter_transforms("engineers", false))
	_place(_finns.multimesh, finns)
	_place(_runners.multimesh, war.fighter_transforms("runners", false))
	_place(_soviets.multimesh, war.fighter_transforms("soviets", false))
	var is_the_leader := in_first_person and war.post() == "platoon_leader"
	_leader.visible = not is_the_leader
	_place(_leader.multimesh, war.fighter_transforms("leader", false))
	var fallen_finns := war.fighter_transforms("finns", true)
	fallen_finns.append_array(war.fighter_transforms("leader", true))
	for kind: String in ["engineers", "runners"]:
		fallen_finns.append_array(war.fighter_transforms(kind, true))
	_place(_fallen_finns.multimesh, fallen_finns)
	var fallen_soviets := war.fighter_transforms("soviets", true)
	_place(_fallen_soviets.multimesh, fallen_soviets)
	_fill(_other_finns.multimesh, war.other_men("finns", around, PEOPLE_WITHIN))
	_fill(_other_soviets.multimesh, war.other_men("soviets", around, PEOPLE_WITHIN))
	_fill(_other_dead_finns.multimesh, war.other_dead("finns", around, PEOPLE_WITHIN))
	_fill(_other_dead_soviets.multimesh, war.other_dead("soviets", around, PEOPLE_WITHIN))
	_stain_the_snow([_fallen_finns, _fallen_soviets, _other_dead_finns, _other_dead_soviets])
	var chosen: Array[Transform3D] = []
	for squad: int in [] if in_first_person else chosen_squads:
		for man in war.squad_transforms(squad):
			chosen.append(Transform3D(Basis.IDENTITY, _on_the_ground(man.origin, 0.1)))
	_place(_chosen.multimesh, chosen)
	_gunfire.show_shots(war.gunfire(around, PEOPLE_WITHIN, in_first_person), shown)
	var cuts: Array[Transform3D] = []
	for cut in war.wire_cuts():
		cuts.append(Transform3D(Basis.IDENTITY, _on_the_ground(Vector3(cut.x, 0.0, cut.y), 0.4)))
	_place(_cuts.multimesh, cuts)


## How far a place on the map is from the middle of a piece.
func _from_piece(corner: Vector2i, here: Vector2) -> float:
	return here.distance_to(Vector2(corner) + Vector2.ONE * LandMesh.SIDE / 2.0)


func _load_piece(corner: Vector2i) -> void:
	var piece := MeshInstance3D.new()
	piece.mesh = LandMesh.build(corner)
	piece.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	var trees := MultiMeshInstance3D.new()
	trees.multimesh = _many(_spruce)
	_fill(trees.multimesh, WarSession.trees(corner, LandMesh.SIDE))
	piece.add_child(trees)
	_pieces[corner] = piece
	_trees.add_child(piece)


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


## Whoever has fallen lies in red snow, so that white on white is seen too.
func _stain_the_snow(fallen: Array[MultiMeshInstance3D]) -> void:
	var stains: Array[Transform3D] = []
	for some in fallen:
		for index in some.multimesh.instance_count:
			var at := some.multimesh.get_instance_transform(index).origin
			stains.append(Transform3D(Basis.IDENTITY, at - Vector3(0.0, 0.14, 0.0)))
	_place(_blood.multimesh, stains)


func _stain() -> CylinderMesh:
	var stain := CylinderMesh.new()
	stain.top_radius = 1.1
	stain.bottom_radius = 1.1
	stain.height = 0.04
	stain.radial_segments = 9
	stain.rings = 0
	var material := StandardMaterial3D.new()
	material.albedo_color = BLOOD
	material.roughness = 1.0
	stain.material = material
	return stain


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


## The same with all of them at once, twelve numbers each.
func _fill(copies: MultiMesh, buffer: PackedFloat32Array) -> void:
	copies.instance_count = buffer.size() / 12
	if not buffer.is_empty():
		copies.buffer = buffer
