class_name BattlefieldView
extends Node3D

## Trees are drawn in square chunks this wide, in metres, so the engine can skip those off screen.
const CHUNK := 25.0
const CHOSEN := Color(1.0, 0.75, 0.2)
const SHOT := Color(1.0, 0.55, 0.15)

var _spruce := SpruceMesh.build()

@onready var _ground: MeshInstance3D = $Ground
@onready var _trees: Node3D = $Trees
@onready var _craters: MultiMeshInstance3D = $Craters
@onready var _finns: MultiMeshInstance3D = $Finns
@onready var _soviets: MultiMeshInstance3D = $Soviets
@onready var _leader: MultiMeshInstance3D = $Leader
@onready var _fallen_finns: MultiMeshInstance3D = $FallenFinns
@onready var _fallen_soviets: MultiMeshInstance3D = $FallenSoviets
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
	_chosen.multimesh = _many(_ring(CHOSEN))
	_shots.mesh = ImmediateMesh.new()
	_shots.material_override = _glowing(SHOT)


func show_ground(war: WarSession) -> void:
	var ground := PlaneMesh.new()
	ground.size = Vector2.ONE * WarSession.battlefield_side()
	_ground.mesh = ground
	_plant(war.tree_transforms())


func show_moving(war: WarSession, chosen_squads: Array[int]) -> void:
	_place(_craters.multimesh, war.crater_transforms())
	_place(_finns.multimesh, war.fighter_transforms("finns", false))
	_place(_soviets.multimesh, war.fighter_transforms("soviets", false))
	_place(_leader.multimesh, war.fighter_transforms("leader", false))
	var fallen_finns := war.fighter_transforms("finns", true)
	fallen_finns.append_array(war.fighter_transforms("leader", true))
	_place(_fallen_finns.multimesh, fallen_finns)
	_place(_fallen_soviets.multimesh, war.fighter_transforms("soviets", true))
	var chosen: Array[Transform3D] = []
	for squad in chosen_squads:
		chosen.append_array(war.squad_transforms(squad))
	_place(_chosen.multimesh, chosen)
	_draw_shots(war.shots())


func _draw_shots(ends: PackedVector2Array) -> void:
	var lines := _shots.mesh as ImmediateMesh
	lines.clear_surfaces()
	if ends.is_empty():
		return
	lines.surface_begin(Mesh.PRIMITIVE_LINES)
	for end in ends:
		lines.surface_add_vertex(Vector3(end.x, 1.2, end.y))
	lines.surface_end()


func _ring(color: Color) -> TorusMesh:
	var ring := TorusMesh.new()
	ring.inner_radius = 0.6
	ring.outer_radius = 0.75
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
