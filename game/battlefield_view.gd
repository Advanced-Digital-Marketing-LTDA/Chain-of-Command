class_name BattlefieldView
extends Node3D

@onready var _ground: MeshInstance3D = $Ground
@onready var _trees: MultiMeshInstance3D = $Trees
@onready var _craters: MultiMeshInstance3D = $Craters


func _ready() -> void:
	_trees.multimesh = _many(SpruceMesh.build())
	_craters.multimesh = _many(CraterMesh.build())


func show_ground(war: WarSession) -> void:
	var ground := PlaneMesh.new()
	ground.size = Vector2.ONE * WarSession.battlefield_side()
	_ground.mesh = ground
	_place(_trees.multimesh, war.tree_transforms())


func show_craters(war: WarSession) -> void:
	_place(_craters.multimesh, war.crater_transforms())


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
