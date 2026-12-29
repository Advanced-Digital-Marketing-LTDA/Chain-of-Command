class_name Models
## The models that art/models.py makes, by their names. Their colors are in their corners.


static func mesh(name: String) -> Mesh:
	var scene := (load("res://models/%s.glb" % name) as PackedScene).instantiate()
	var found := scene.find_children("*", "MeshInstance3D", true, false)
	var model := (found[0] as MeshInstance3D).mesh
	scene.free()
	model.surface_set_material(0, painted(1.0))
	return model


static func painted(roughness: float) -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	material.vertex_color_use_as_albedo = true
	material.roughness = roughness
	return material
