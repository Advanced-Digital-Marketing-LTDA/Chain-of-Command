class_name Models
## The models that art/models.py and art/trees.py make, by their names. Their colors are in their corners.

const SPRUCE_BARK := 12.0
const PINE_BARK := 11.0


static func mesh(name: String) -> Mesh:
	var scene := (load("res://models/%s.glb" % name) as PackedScene).instantiate()
	var found := scene.find_children("*", "MeshInstance3D", true, false)
	var model := (found[0] as MeshInstance3D).mesh
	scene.free()
	model.surface_set_material(0, _covered(preload("res://painted.gdshader")))
	return model


## In the player's own hands.
static func held(name: String) -> Mesh:
	var model := mesh(name)
	model.surface_set_material(0, _covered(preload("res://held.gdshader")))
	return model


static func in_the_sky(name: String) -> Mesh:
	var model := mesh(name)
	model.surface_set_material(0, _covered(preload("res://painted_in_the_sky.gdshader")))
	return model


## A spruce or a pine: close by, in between as `_mid`, and far away as `_far`.
static func tree(name: String) -> Mesh:
	var model := mesh(name)
	var wood := _covered(preload("res://tree.gdshader"))
	var picture := name.trim_suffix("_mid")
	wood.set_shader_parameter("leaves", load("res://textures/%s.webp" % picture))
	wood.set_shader_parameter("snow", load("res://textures/%s_snow.webp" % picture))
	wood.set_shader_parameter("whole", name.ends_with("_far"))
	var is_pine := name.begins_with("pine")
	wood.set_shader_parameter("bark", PINE_BARK if is_pine else SPRUCE_BARK)
	wood.set_shader_parameter("bark_color", Color(0.3, 0.23, 0.19) if is_pine else Color(0.29, 0.25, 0.22))
	wood.set_shader_parameter("bark_color_above", Color(0.5, 0.29, 0.17) if is_pine else Color(0.29, 0.25, 0.22))
	model.surface_set_material(0, wood)
	return model


static func _covered(shader: Shader) -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = shader
	return material


## Without a photograph on it.
static func painted(roughness: float) -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	material.vertex_color_use_as_albedo = true
	material.roughness = roughness
	return material
