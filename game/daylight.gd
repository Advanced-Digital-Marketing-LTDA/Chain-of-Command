class_name Daylight
extends Node3D
## Moves the light through the days and nights of Karelia, and shows the weather.

const SECONDS_PER_DAY := 86400
## When the first light comes, the sun rises and sets, and the last light goes, in hours on a day early in
## the war.
const USUAL: Array[float] = [8.25, 9.25, 15.0, 16.0]
## How much light a whole cover of clouds leaves of the sun, how much more comes from all sides then, and its color.
const THROUGH_CLOUDS := 0.12
const FROM_ALL_SIDES := 1.5
const FOG_HIDES_THE_SKY_FROM := 1000.0
const GREY := Color(0.72, 0.75, 0.79)

## How far men see in metres. At night, this is 40% of how far their rifles reach.
const SEES_BY_DAY := 520.0
const SEES_BY_NIGHT := 44.0
## The haze begins at this part of that.
const HAZE_BEGINS := 0.115
## The haze at its end hides everything, so that it is a little further off than men can see.
const HAZE_HIDES := 1.1
## From above, the snow may be as white as paper. Along the ground, its hills have to be seen.
const EXPOSED_FROM_ABOVE := 1.2
const EXPOSED_IN_PERSON := 1.1
## At night, this part of it.
const EXPOSED_BY_NIGHT := 0.6

const SUN := Color(1.0, 0.9, 0.77)
const LOW_SUN := Color(1.0, 0.6, 0.36)
const MOON := Color(0.66, 0.77, 1.0)
## The light that comes from all sides.
const DAY_LIGHT := Color(0.58, 0.7, 0.92)
const NIGHT_LIGHT := Color(0.24, 0.3, 0.44)
const DAY_SKY := Color(0.33, 0.5, 0.78)
const NIGHT_SKY := Color(0.025, 0.045, 0.11)
const DAY_HORIZON := Color(0.76, 0.81, 0.87)
const NIGHT_HORIZON := Color(0.11, 0.16, 0.29)

var _sky := ShaderMaterial.new()
var _is_hazy := false
var _sight := SEES_BY_DAY

## Shade in corners, which modest computers do without.
var fine_light := true:
	set(is_fine):
		fine_light = is_fine
		_environment.ssao_enabled = is_fine

## How far men see by day here, in metres.
var sees_by_day := SEES_BY_DAY
var _hours := PackedFloat32Array(USUAL)
## How much of the sky is covered, from 0 to 1, and how far one sees through the air, in metres.
var _clouds := 0.3
var _visibility := INF

@onready var _light: DirectionalLight3D = $Light
@onready var _environment: Environment = ($World as WorldEnvironment).environment


func _ready() -> void:
	_sky.shader = preload("res://sky.gdshader")
	_sky.set_shader_parameter("clouds", NoiseShapes.texture(512, 4.0, false))
	var sky := Sky.new()
	sky.sky_material = _sky
	# Only ice and steel mirror it, and not sharply.
	sky.radiance_size = Sky.RADIANCE_SIZE_64
	sky.process_mode = Sky.PROCESS_MODE_INCREMENTAL
	_environment.sky = sky
	_environment.background_mode = Environment.BG_SKY
	_environment.reflected_light_source = Environment.REFLECTION_SOURCE_SKY
	_environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	# As film sees it: what is bright grows pale and keeps its shape.
	_environment.tonemap_mode = Environment.TONE_MAPPER_AGX
	_environment.adjustment_enabled = true
	_environment.adjustment_contrast = 1.18
	_environment.adjustment_saturation = 1.15
	_environment.ssao_radius = 1.6
	_environment.ssao_intensity = 2.2
	_environment.ssao_light_affect = 0.15
	_environment.ssao_enabled = fine_light
	_environment.glow_enabled = true
	_environment.glow_intensity = 0.5
	_environment.glow_bloom = 0.0
	_environment.glow_hdr_threshold = 1.3


func split_shadows(into: DirectionalLight3D.ShadowMode) -> void:
	_light.directional_shadow_mode = into


## The light and the weather from now on, as `WarSession.daylight()` and `WarSession.weather()` describe them.
func show_weather(hours: PackedFloat32Array, weather: Dictionary) -> void:
	_hours = hours
	_clouds = weather.clouds
	_visibility = weather.visibility


func show_time(unix_time: int) -> void:
	var hour := posmod(unix_time, SECONDS_PER_DAY) / 3600.0
	var day := daylight_at(hour)
	var crossed := _crossing(hour)
	# The nearer to the horizon, the redder it is.
	var low := absf(crossed * 2.0 - 1.0) ** 2.0
	# Fog hides the sky too.
	var hidden := maxf(_clouds, 1.0 - _visibility / FOG_HIDES_THE_SKY_FROM)
	var cover := hidden * hidden
	_light.rotation_degrees = Vector3(lerpf(-24.0, -13.0, low), lerpf(40.0, 100.0, crossed), 0.0)
	_light.light_color = MOON.lerp(SUN.lerp(LOW_SUN, low), day)
	_light.light_energy = lerpf(0.3, 1.2, day) * lerpf(1.0, THROUGH_CLOUDS, cover)
	_environment.ambient_light_color = NIGHT_LIGHT.lerp(DAY_LIGHT.lerp(GREY, cover), day)
	_environment.ambient_light_energy = lerpf(0.85, 0.62, day) * lerpf(1.0, FROM_ALL_SIDES, cover * day)
	var horizon := NIGHT_HORIZON.lerp(DAY_HORIZON.lerp(Color(0.88, 0.74, 0.66), 0.55 * low).lerp(GREY, cover), day)
	_environment.fog_light_color = horizon
	_sight = minf(lerpf(SEES_BY_NIGHT, sees_by_day, day), _visibility)
	var hazy := haze()
	_environment.fog_depth_begin = hazy.x
	_environment.fog_depth_end = hazy.y
	_environment.tonemap_exposure = (EXPOSED_IN_PERSON if _is_hazy else EXPOSED_FROM_ABOVE) * lerpf(EXPOSED_BY_NIGHT, 1.0, day)
	_sky.set_shader_parameter("day", day)
	_sky.set_shader_parameter("cover", hidden)
	_sky.set_shader_parameter("above", NIGHT_SKY.lerp(DAY_SKY, day))
	_sky.set_shader_parameter("horizon", horizon)
	_sky.set_shader_parameter("glow", Color(0.32, 0.38, 0.5).lerp(_light.light_color, day))


## How light something is that has no shade of its own, such as smoke.
func on_everything() -> Color:
	var all := _environment.ambient_light_color * _environment.ambient_light_energy + _light.light_color * _light.light_energy * 0.45
	return Color(minf(all.r, 1.0), minf(all.g, 1.0), minf(all.b, 1.0))


## How far men see now, in metres.
func sight() -> float:
	return _sight


## Where the haze begins and where it hides everything, in metres from the eye. There is none from above.
func haze() -> Vector2:
	return Vector2(HAZE_BEGINS, HAZE_HIDES) * _sight if _is_hazy else Vector2(1.0e6, 2.0e6)


## Shadows reach this far from the camera, in metres.
func cast_shadows_up_to(metres: float) -> void:
	_light.directional_shadow_max_distance = metres


## Haze hides where the ground that is loaded ends from someone who looks along it.
func show_haze(is_hazy: bool) -> void:
	_is_hazy = is_hazy
	_environment.fog_enabled = is_hazy
	_environment.fog_mode = Environment.FOG_MODE_DEPTH
	_environment.fog_sky_affect = 0.0


## 1 in daylight and 0 at night.
func daylight_at(hour: float) -> float:
	var dawn := smoothstep(_hours[0], _hours[1], hour)
	var dusk := smoothstep(_hours[2], _hours[3], hour)
	return dawn - dusk


## The sun crosses from 0 to 1 by day, and the moon crosses back by night.
func _crossing(hour: float) -> float:
	var sunrise := _hours[1]
	var sunset := _hours[2]
	if hour >= sunrise and hour < sunset:
		return inverse_lerp(sunrise, sunset, hour)
	return 1.0 - fposmod(hour - sunset, 24.0) / (24.0 - sunset + sunrise)
