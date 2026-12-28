class_name BattlefieldView
extends Node3D

## Trees are drawn in square chunks this wide, in metres, so the engine can skip those off screen.
const CHUNK := 25.0
const CHOSEN := Color(1.0, 0.75, 0.2)
const SHOT := Color(1.0, 0.55, 0.15)
const WIRE := Color(0.12, 0.1, 0.1)
const CUT := Color(0.9, 0.1, 0.1)

## The snow reaches this far around the platoon, in metres. It is darker than the edge of the screen.
const SNOW_REACHES := 700.0

var _spruce := SpruceMesh.build()
## Whatever stays where the closest strongpoint is.
var _strongpoint := Node3D.new()
var _wire := MeshInstance3D.new()
var _cuts := MultiMeshInstance3D.new()
var _trench := MeshInstance3D.new()
var _posts := MeshInstance3D.new()
var _strands := MeshInstance3D.new()
## Gaps in the barbed wire, the strongpoint and the middle of the ground as they are drawn now.
var _gaps_drawn: PackedFloat32Array = []
var _strongpoint_drawn: PackedVector2Array = []
var _middle_drawn := Vector2.INF
var _wire_drawn := false

@onready var _ground: MeshInstance3D = $Ground
@onready var _trees: Node3D = $Trees
@onready var _craters: MultiMeshInstance3D = $Craters
@onready var _finns: MultiMeshInstance3D = $Finns
@onready var _soviets: MultiMeshInstance3D = $Soviets
@onready var _leader: MultiMeshInstance3D = $Leader
@onready var _fallen_finns: MultiMeshInstance3D = $FallenFinns
@onready var _fallen_soviets: MultiMeshInstance3D = $FallenSoviets
@onready var _tanks: MultiMeshInstance3D = $Tanks
@onready var _wrecks: MultiMeshInstance3D = $Wrecks
@onready var _bunkers: MultiMeshInstance3D = $Bunkers
@onready var _ruins: MultiMeshInstance3D = $Ruins
@onready var _chosen: MultiMeshInstance3D = $Chosen
@onready var _shots: MeshInstance3D = $Shots


func _ready() -> void:
	_craters.multimesh = _many(CraterMesh.build())
	var finn := ManMesh.build(ManMesh.SNOWSUIT, ManMesh.SNOWSUIT)
	var soviet := ManMesh.build(ManMesh.GREATCOAT, ManMesh.HELMET)
	_finns.multimesh = _many(finn)
	_fallen_finns.multimesh = _many(finn)
	_soviets.multimesh = _many(soviet)
	_fallen_soviets.multimesh = _many(soviet)
	_leader.multimesh = _many(ManMesh.build(ManMesh.SNOWSUIT, ManMesh.LEADER_HAT))
	_tanks.multimesh = _many(TankMesh.build())
	_wrecks.multimesh = _many(TankMesh.build_wreck())
	_bunkers.multimesh = _many(WorksMesh.build_bunker())
	_ruins.multimesh = _many(WorksMesh.build_ruin())
	_chosen.multimesh = _many(_ring(CHOSEN, 0.75))
	_wire.mesh = ImmediateMesh.new()
	_wire.material_override = _glowing(WIRE)
	var land := MeshInstance3D.new()
	land.mesh = LandMesh.build()
	land.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(land)
	add_child(_strongpoint)
	_strongpoint.add_child(_wire)
	_trench.mesh = WorksMesh.build_trench(WarSession.trench())
	_strongpoint.add_child(_trench)
	_strongpoint.add_child(_posts)
	_strands.mesh = ImmediateMesh.new()
	_strands.material_override = _glowing(WIRE)
	_strongpoint.add_child(_strands)
	_cuts.multimesh = _many(_ring(CUT, 3.0))
	_strongpoint.add_child(_cuts)
	_shots.mesh = ImmediateMesh.new()
	_shots.material_override = _glowing(SHOT)


	var ground := PlaneMesh.new()
	ground.size = Vector2.ONE * SNOW_REACHES
	_ground.mesh = ground


func show_ground(war: WarSession) -> void:
	_middle_drawn = war.ground_middle()
	_ground.position = Vector3(_middle_drawn.x, -0.1, _middle_drawn.y)
	_plant(war.tree_transforms())
	_strongpoint_drawn = war.strongpoint()
	_strongpoint.visible = not _strongpoint_drawn.is_empty()
	for middle in _strongpoint_drawn:
		_strongpoint.position = Vector3(middle.x, 0.0, middle.y)
	_wire_drawn = not war.wire().is_empty()
	_draw_lines(_wire, war.wire(), 0.6)
	_draw_barbed_wire(war.gaps())


func show_moving(war: WarSession, chosen_squads: Array[int]) -> void:
	_place(_craters.multimesh, war.crater_transforms())
	var has_moved := war.ground_middle() != _middle_drawn or war.strongpoint() != _strongpoint_drawn
	if has_moved or war.wire().is_empty() == _wire_drawn:
		show_ground(war)
	elif war.gaps() != _gaps_drawn:
		_draw_barbed_wire(war.gaps())
	_place(_tanks.multimesh, war.tank_transforms(false))
	_place(_wrecks.multimesh, war.tank_transforms(true))
	_place(_bunkers.multimesh, war.bunker_transforms(false))
	_place(_ruins.multimesh, war.bunker_transforms(true))
	var finns := war.fighter_transforms("finns", false)
	finns.append_array(war.fighter_transforms("engineers", false))
	_place(_finns.multimesh, finns)
	_place(_soviets.multimesh, war.fighter_transforms("soviets", false))
	_place(_leader.multimesh, war.fighter_transforms("leader", false))
	var fallen_finns := war.fighter_transforms("finns", true)
	fallen_finns.append_array(war.fighter_transforms("leader", true))
	fallen_finns.append_array(war.fighter_transforms("engineers", true))
	_place(_fallen_finns.multimesh, fallen_finns)
	_place(_fallen_soviets.multimesh, war.fighter_transforms("soviets", true))
	var chosen: Array[Transform3D] = []
	for squad in chosen_squads:
		for man in war.squad_transforms(squad):
			chosen.append(Transform3D(Basis.IDENTITY, Vector3(man.origin.x, 0.1, man.origin.z)))
	_place(_chosen.multimesh, chosen)
	_draw_lines(_shots, war.shots(), 1.2)
	var cuts: Array[Transform3D] = []
	for cut in war.wire_cuts():
		cuts.append(Transform3D(Basis.IDENTITY, Vector3(cut.x, 0.4, cut.y)))
	_place(_cuts.multimesh, cuts)


func _draw_barbed_wire(gaps: PackedFloat32Array) -> void:
	_gaps_drawn = gaps
	var corners := WarSession.barbed_wire()
	_posts.mesh = WorksMesh.build_posts(corners, gaps)
	_draw_lines(_strands, WorksMesh.strands(corners, gaps), 0.8)


## Draws a line between each pair of points, this high above the ground.
func _draw_lines(on: MeshInstance3D, ends: PackedVector2Array, height: float) -> void:
	var lines := on.mesh as ImmediateMesh
	lines.clear_surfaces()
	if ends.is_empty():
		return
	lines.surface_begin(Mesh.PRIMITIVE_LINES)
	for end in ends:
		lines.surface_add_vertex(Vector3(end.x, height, end.y))
	lines.surface_end()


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


func _plant(trees: Array[Transform3D]) -> void:
	for old in _trees.get_children():
		_trees.remove_child(old)
		old.queue_free()
	var chunks: Dictionary[Vector2i, Array] = {}
	for tree in trees:
		var square := Vector2i((Vector2(tree.origin.x, tree.origin.z) / CHUNK).floor())
		chunks.get_or_add(square, [] as Array[Transform3D]).append(tree)
	for square in chunks:
		var chunk := MultiMeshInstance3D.new()
		chunk.multimesh = _many(_spruce)
		_place(chunk.multimesh, chunks[square])
		_trees.add_child(chunk)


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
