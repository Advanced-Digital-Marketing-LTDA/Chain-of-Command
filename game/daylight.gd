class_name Daylight
extends Node3D
## Moves the light through the short days and long nights of a Karelian December.

const SECONDS_PER_DAY := 86400
const SUNRISE := 9.25
const SUNSET := 15.0
## Hours for dusk to become night, and night to become dawn.
const TWILIGHT := 1.0

const SUN := Color(1.0, 0.88, 0.74)
const MOON := Color(0.55, 0.68, 1.0)
const DAY_SKY := Color(0.6, 0.7, 0.88)
const NIGHT_SKY := Color(0.2, 0.28, 0.48)

@onready var _light: DirectionalLight3D = $Light
@onready var _environment: Environment = ($World as WorldEnvironment).environment


func show_time(unix_time: int) -> void:
	var hour := posmod(unix_time, SECONDS_PER_DAY) / 3600.0
	var day := daylight_at(hour)
	_light.rotation_degrees = Vector3(-24.0, lerpf(40.0, 100.0, _crossing(hour)), 0.0)
	_light.light_color = MOON.lerp(SUN, day)
	_light.light_energy = lerpf(0.3, 1.1, day)
	_environment.ambient_light_color = NIGHT_SKY.lerp(DAY_SKY, day)
	_environment.background_color = NIGHT_SKY.lerp(DAY_SKY, day)


## Shadows reach this far from the camera, in metres.
func cast_shadows_up_to(metres: float) -> void:
	_light.directional_shadow_max_distance = metres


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
