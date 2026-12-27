class_name BattlefieldView
extends Node3D

## Trees are drawn in square chunks this wide, in metres, so the engine can skip those off screen.
const CHUNK := 25.0

var _spruce := SpruceMesh.build()

@onready var _ground: MeshInstance3D = $Ground
@onready var _trees: Node3D = $Trees
@onready var _craters: MultiMeshInstance3D = $Craters
@onready var _finns: MultiMeshInstance3D = $Finns
@onready var _soviets: MultiMeshInstance3D = $Soviets
@onready var _tanks: MultiMeshInstance3D = $Tanks


func _ready() -> void:
	_craters.multimesh = _many(CraterMesh.build())
	_finns.multimesh = _many(ManMesh.build(ManMesh.SNOWSUIT, ManMesh.SNOWSUIT))
	_soviets.multimesh = _many(ManMesh.build(ManMesh.GREATCOAT, ManMesh.HELMET))
	_tanks.multimesh = _many(TankMesh.build())


func show_ground(war: WarSession) -> void:
	var ground := PlaneMesh.new()
	ground.size = Vector2.ONE * WarSession.battlefield_side()
	_ground.mesh = ground
	_plant(war.tree_transforms())


func show_moving(war: WarSession) -> void:
	_place(_craters.multimesh, war.crater_transforms())
	_place(_finns.multimesh, war.finn_transforms())
	_place(_soviets.multimesh, war.soviet_transforms())
	_place(_tanks.multimesh, war.tank_transforms())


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
