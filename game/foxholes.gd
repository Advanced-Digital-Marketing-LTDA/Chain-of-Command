class_name Foxholes
extends MultiMeshInstance3D
## The holes that men dig for themselves, and the openings in the snow above them.

## They are drawn this close, in metres.
const WITHIN := 150.0
## How far a hole reaches over the edge of a piece of ground, in metres.
const REACHES := 1.0

## What is open in each piece of ground now, by its instance, measured from its north-western corner.
var _open: Dictionary[int, PackedVector2Array] = {}
## What was drawn last, and on which pieces.
var _holes: Array[Transform3D] = []
var _ground: Array[int] = []


func _init() -> void:
	multimesh = MultiMesh.new()
	multimesh.transform_format = MultiMesh.TRANSFORM_3D
	multimesh.mesh = Models.mesh("foxhole")


## Draws them and opens these pieces of ground, whose north-western corners are drawn at these places, as x and z.
func show_holes(holes: Array[Transform3D], pieces: Dictionary[MeshInstance3D, Vector2]) -> void:
	var ground: Array[int] = []
	for piece in pieces:
		ground.append(piece.get_instance_id())
	if holes == _holes and ground == _ground:
		return
	_holes = holes
	_ground = ground
	multimesh.instance_count = holes.size()
	for index in holes.size():
		multimesh.set_instance_transform(index, holes[index])
	for id: int in _open.keys():
		if not is_instance_id_valid(id):
			_open.erase(id)
	for piece in pieces:
		var places := _on_it(holes, pieces[piece])
		var id := piece.get_instance_id()
		if places != _open.get(id, PackedVector2Array()):
			_open[id] = places
			LandMesh.open_ground(piece.mesh.surface_get_material(0) as ShaderMaterial, places)


func _on_it(holes: Array[Transform3D], corner: Vector2) -> PackedVector2Array:
	var piece := Rect2(Vector2.ZERO, Vector2.ONE * LandMesh.SIDE).grow(REACHES)
	var places: PackedVector2Array = []
	for hole in holes:
		var place := Vector2(corner.x - hole.origin.x, corner.y - hole.origin.z)
		if piece.has_point(place):
			places.append(place)
	return places
