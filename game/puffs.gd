class_name Puffs
extends MultiMeshInstance3D
## Smoke, thrown up earth and fire, drawn at once. Each frame starts with `clear`, takes any number of
## `add`, and ends with `show_them`.

const NUMBERS := 20

var _numbers: PackedFloat32Array = []


func _init() -> void:
	var quad := QuadMesh.new()
	quad.size = Vector2.ONE * 2.0
	var material := ShaderMaterial.new()
	material.shader = preload("res://puff.gdshader")
	material.set_shader_parameter("shapes", NoiseShapes.texture(128, 5.0, false))
	quad.material = material
	multimesh = MultiMesh.new()
	multimesh.transform_format = MultiMesh.TRANSFORM_3D
	multimesh.use_colors = true
	multimesh.use_custom_data = true
	multimesh.mesh = quad
	cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF


## How light everything is that doesn't glow, and from where to where the haze hides it, in metres.
func light_up(light: Color, haze: Vector2) -> void:
	var material: ShaderMaterial = multimesh.mesh.surface_get_material(0)
	material.set_shader_parameter("light", light)
	material.set_shader_parameter("haze", haze)


func clear() -> void:
	_numbers.clear()


## `size` is half its width and height in metres, `who` any number that stays the same for this puff, and
## `glows` how much light it gives off by itself.
func add(at: Vector3, size: Vector2, color: Color, who: float, glows := 0.0) -> void:
	if color.a <= 0.0:
		return
	_numbers.append_array([
		size.x, 0.0, 0.0, at.x, 0.0, size.y, 0.0, at.y, 0.0, 0.0, size.x, at.z,
		color.r, color.g, color.b, color.a, fposmod(who, 1.0), glows, 0.0, 0.0,
	])


func show_them() -> void:
	multimesh.instance_count = _numbers.size() / NUMBERS
	if not _numbers.is_empty():
		multimesh.buffer = _numbers


func count() -> int:
	return multimesh.instance_count
