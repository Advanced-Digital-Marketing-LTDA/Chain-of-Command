extends Node3D

const BATTLEFIELD_SEED := 1939

@onready var _ground: MeshInstance3D = $Ground
@onready var _trees: MultiMeshInstance3D = $Trees


func _ready() -> void:
	var battlefield := BattlefieldView.generate(BATTLEFIELD_SEED)
	var ground := PlaneMesh.new()
	ground.size = Vector2.ONE * battlefield.side()
	_ground.mesh = ground
	_plant(battlefield.tree_transforms())


func _plant(transforms: Array[Transform3D]) -> void:
	var trees := MultiMesh.new()
	trees.transform_format = MultiMesh.TRANSFORM_3D
	trees.mesh = SpruceMesh.build()
	trees.instance_count = transforms.size()
	for index in transforms.size():
		trees.set_instance_transform(index, transforms[index])
	_trees.multimesh = trees
