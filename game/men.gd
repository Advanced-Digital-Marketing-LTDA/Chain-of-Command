class_name Men
extends Node3D
## Everyone of one kind who is close by, in the pose they have now. art/men.py makes their models.

## Whoever is further from the middle of what is drawn than this is drawn with fewer corners, in metres.
const DETAILED_WITHIN := 70.0
## Numbers for each man in a buffer.
const ROW := 16
## No pose reaches further from the place where a man is.
const REACH := AABB(Vector3(-1.6, -0.3, -1.8), Vector3(3.2, 2.4, 3.6))

var _close := MultiMeshInstance3D.new()
var _far := MultiMeshInstance3D.new()
## The shadows of those close by. Nobody sees that they have fewer corners, and those further off have none.
var _shadows := MultiMeshInstance3D.new()
var _materials: Array[ShaderMaterial] = []


func _init(kind: String) -> void:
	_close.multimesh = _load("res://models/%s.men" % kind)
	_far.multimesh = _load("res://models/%s_far.men" % kind)
	_shadows.multimesh = _many(_far.multimesh.mesh)
	_close.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_far.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_shadows.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_SHADOWS_ONLY
	for men: MultiMeshInstance3D in [_close, _far, _shadows]:
		add_child(men)


## The buffers are what `WarSession.people` gives, for those close by and those further off.
func show_men(close: PackedFloat32Array, far: PackedFloat32Array, seconds: float) -> void:
	_fill(_close.multimesh, close)
	_fill(_shadows.multimesh, close)
	_fill(_far.multimesh, far)
	for material in _materials:
		material.set_shader_parameter("seconds", seconds)


func count() -> int:
	return _close.multimesh.instance_count + _far.multimesh.instance_count


func _fill(men: MultiMesh, buffer: PackedFloat32Array) -> void:
	men.instance_count = buffer.size() / ROW
	if not buffer.is_empty():
		men.buffer = buffer


## Reads a file as art/men.py describes it.
func _load(path: String) -> MultiMesh:
	var data := FileAccess.get_file_as_bytes(path)
	assert(not data.is_empty(), "%s can't be read" % path)
	var corners := data.decode_s32(0)
	var frames := data.decode_s32(4)
	var indices := data.decode_s32(8)
	var colors_at := 12 + indices * 4
	var places_at := colors_at + corners * 4
	var normals_at := places_at + corners * frames * 8
	var places := Image.create_from_data(corners, frames, false, Image.FORMAT_RGBAH, data.slice(places_at, normals_at))
	var normals := Image.create_from_data(corners, frames, false, Image.FORMAT_RGBAH, data.slice(normals_at))
	var colors: PackedColorArray = []
	for corner in corners:
		var at := colors_at + corner * 4
		colors.append(Color8(data[at], data[at + 1], data[at + 2]).srgb_to_linear())
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	var standing: PackedVector3Array = []
	var upright: PackedVector3Array = []
	for corner in corners:
		var place := places.get_pixel(corner, 0)
		standing.append(Vector3(place.r, place.g, place.b))
		var normal := normals.get_pixel(corner, 0)
		upright.append(Vector3(normal.r, normal.g, normal.b))
	arrays[Mesh.ARRAY_VERTEX] = standing
	arrays[Mesh.ARRAY_NORMAL] = upright
	arrays[Mesh.ARRAY_COLOR] = colors
	arrays[Mesh.ARRAY_INDEX] = data.slice(12, colors_at).to_int32_array()
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	mesh.custom_aabb = REACH
	var material := ShaderMaterial.new()
	material.shader = preload("res://crowd.gdshader")
	material.set_shader_parameter("places", ImageTexture.create_from_image(places))
	material.set_shader_parameter("normals", ImageTexture.create_from_image(normals))
	mesh.surface_set_material(0, material)
	_materials.append(material)
	return _many(mesh)


func _many(mesh: Mesh) -> MultiMesh:
	var men := MultiMesh.new()
	men.transform_format = MultiMesh.TRANSFORM_3D
	men.use_custom_data = true
	men.mesh = mesh
	return men
