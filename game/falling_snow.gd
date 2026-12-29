class_name FallingSnow
extends GPUParticles3D
## A few flakes that drift down around whoever looks.

const FLAKES := 1400
const REACHES := Vector3(26.0, 9.0, 26.0)
const FALLS_FOR := 12.0


func _init() -> void:
	amount = FLAKES
	lifetime = FALLS_FOR
	preprocess = FALLS_FOR
	visibility_aabb = AABB(-REACHES * 1.5, REACHES * 3.0)
	cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	var falls := ParticleProcessMaterial.new()
	falls.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
	falls.emission_box_extents = REACHES
	falls.direction = Vector3(0.45, -1.0, 0.25)
	falls.spread = 12.0
	falls.initial_velocity_min = 0.5
	falls.initial_velocity_max = 1.0
	falls.gravity = Vector3.ZERO
	falls.turbulence_enabled = true
	falls.turbulence_noise_strength = 0.35
	falls.turbulence_noise_scale = 3.0
	falls.scale_min = 0.5
	falls.scale_max = 1.3
	process_material = falls
	var flake := QuadMesh.new()
	flake.size = Vector2.ONE * 0.028
	var white := StandardMaterial3D.new()
	white.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	white.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
	white.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	white.albedo_color = Color(0.95, 0.97, 1.0, 0.8)
	white.distance_fade_mode = BaseMaterial3D.DISTANCE_FADE_PIXEL_ALPHA
	white.distance_fade_min_distance = 0.3
	white.distance_fade_max_distance = 1.2
	flake.material = white
	draw_pass_1 = flake


## Around this place, for as long as the war isn't paused.
func fall(around: Vector3, light: Color, is_paused: bool) -> void:
	position = around
	speed_scale = 0.0 if is_paused else 1.0
	var white := (draw_pass_1 as QuadMesh).material as StandardMaterial3D
	white.albedo_color = Color(light.r, light.g, light.b, 0.8)
