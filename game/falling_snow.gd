class_name FallingSnow
extends GPUParticles3D
## Flakes that come down around whoever looks, as many and as fast as the weather has them.

const FLAKES := 12000
## All of them fall when so many millimetres of water come down in an hour.
const AT_MOST := 1.5
## In this much wind they fly so many times as fast, in metres a second.
const WILD_WIND := 15.0
const FASTER := 5.0
const REACHES := Vector3(13.0, 6.0, 13.0)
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
	flake.size = Vector2.ONE * 0.05
	var white := StandardMaterial3D.new()
	white.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	white.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
	white.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	white.albedo_color = Color(0.95, 0.97, 1.0, 0.8)
	white.distance_fade_mode = BaseMaterial3D.DISTANCE_FADE_PIXEL_ALPHA
	white.distance_fade_min_distance = 0.8
	white.distance_fade_max_distance = 2.5
	white.albedo_texture = _round()
	flake.material = white
	draw_pass_1 = flake


## A soft round spot.
func _round() -> GradientTexture2D:
	var fades := Gradient.new()
	fades.set_color(0, Color.WHITE)
	fades.set_color(1, Color(1.0, 1.0, 1.0, 0.0))
	var spot := GradientTexture2D.new()
	spot.gradient = fades
	spot.width = 16
	spot.height = 16
	spot.fill = GradientTexture2D.FILL_RADIAL
	spot.fill_from = Vector2(0.5, 0.5)
	spot.fill_to = Vector2(1.0, 0.5)
	return spot


## Around this place, in the weather that `WarSession.weather()` describes, for as long as the war isn't
## paused.
func fall(around: Vector3, light: Color, is_paused: bool, weather: Dictionary) -> void:
	var fell := visible
	visible = weather.snowfall > 0.0
	if not visible:
		return
	if not fell:
		# The air is full of them at once.
		restart()
	position = around
	amount_ratio = clampf(weather.snowfall / AT_MOST, 0.05, 1.0)
	speed_scale = 0.0 if is_paused else lerpf(1.0, FASTER, clampf(weather.wind / WILD_WIND, 0.0, 1.0))
	var white := (draw_pass_1 as QuadMesh).material as StandardMaterial3D
	# They stand out from a grey sky.
	var bright := light * 1.6
	white.albedo_color = Color(bright.r, bright.g, bright.b, 0.9)
