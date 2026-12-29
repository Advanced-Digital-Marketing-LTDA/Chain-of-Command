class_name Daylight
extends Node3D
## Moves the light through the short days and long nights of a Karelian December.

const SECONDS_PER_DAY := 86400
const SUNRISE := 9.25
const SUNSET := 15.0
## Hours for dusk to become night, and night to become dawn.
const TWILIGHT := 1.0

## In metres from the eye.
const HAZE_BEGINS := 120.0
const HAZE_ENDS := 520.0
const DIMMED := 0.62
const AMBIENT := 0.55

const SUN := Color(1.0, 0.88, 0.74)
const MOON := Color(0.55, 0.68, 1.0)
const DAY_SKY := Color(0.6, 0.7, 0.88)
const NIGHT_SKY := Color(0.2, 0.28, 0.48)

## Of the sun and the moon.
var _brightness := 1.0

@onready var _light: DirectionalLight3D = $Light
@onready var _environment: Environment = ($World as WorldEnvironment).environment


func show_time(unix_time: int) -> void:
	var hour := posmod(unix_time, SECONDS_PER_DAY) / 3600.0
	var day := daylight_at(hour)
	_light.rotation_degrees = Vector3(-24.0, lerpf(40.0, 100.0, _crossing(hour)), 0.0)
	_light.light_color = MOON.lerp(SUN, day)
	_light.light_energy = lerpf(0.3, 1.1, day) * _brightness
	_environment.ambient_light_color = NIGHT_SKY.lerp(DAY_SKY, day)
	_environment.background_color = NIGHT_SKY.lerp(DAY_SKY, day)
	_environment.fog_light_color = _environment.background_color


## Shadows reach this far from the camera, in metres.
func cast_shadows_up_to(metres: float) -> void:
	_light.directional_shadow_max_distance = metres


## Haze hides where the ground that is loaded ends from someone who looks along it.
func show_haze(is_hazy: bool) -> void:
	_environment.fog_enabled = is_hazy
	# From above, the snow may be as white as paper. Along the ground, its hills have to be seen.
	_brightness = DIMMED if is_hazy else 1.0
	_environment.ambient_light_energy = AMBIENT * _brightness
	_environment.fog_mode = Environment.FOG_MODE_DEPTH
	_environment.fog_depth_begin = HAZE_BEGINS
	_environment.fog_depth_end = HAZE_ENDS


## 1 in daylight and 0 at night.
static func daylight_at(hour: float) -> float:
	var dawn := smoothstep(SUNRISE - TWILIGHT, SUNRISE, hour)
	var dusk := smoothstep(SUNSET, SUNSET + TWILIGHT, hour)
	return dawn - dusk


## The sun crosses from 0 to 1 by day, and the moon crosses back by night.
func _crossing(hour: float) -> float:
	if hour >= SUNRISE and hour < SUNSET:
		return inverse_lerp(SUNRISE, SUNSET, hour)
	return 1.0 - fposmod(hour - SUNSET, 24.0) / (24.0 - SUNSET + SUNRISE)
