class_name Rifle
extends Node3D
## The M/27 rifle of the Finnish Army in the hands of the player, seen over its sights or from the hip.
## It points along -z, and its origin is the notch of the rear sight. In metres.

const BIRCH := Color(0.55, 0.34, 0.17)
const DARK_BIRCH := Color(0.43, 0.26, 0.13)
const STEEL := Color(0.13, 0.14, 0.16)
const BRIGHT_STEEL := Color(0.36, 0.38, 0.41)
const BRASS := Color(0.75, 0.56, 0.24)
const MITTEN := Color(0.42, 0.4, 0.36)

## Where it is held: at the hip and with the sights before the eye.
const AT_THE_HIP := Vector3(0.13, -0.13, -0.36)
const AT_THE_EYE := Vector3(0.0, 0.0, -0.3)
## While it is loaded.
const LOWERED := Vector3(0.05, -0.1, 0.03)
const TILTED := Vector3(0.35, 0.2, 0.35)
## How far back the bolt goes, and how far up its handle turns.
const BOLT_TRAVELS := 0.1
const BOLT_TURNS := PI / 2.0
const BOLT_LOWERS := 0.085
## In seconds: how fast it comes up to the eye, how long it kicks, and how long the flash is seen.
const RAISES_IN := 0.22
const KICKS_FOR := 0.35
const FLASH_LASTS := 0.05
const KICK := 0.05
const FRONT_SIGHT := -0.62

var _bolt := Node3D.new()
var _clip := MeshInstance3D.new()
var _flash := MeshInstance3D.new()
## How far it is up, from 0 at the hip to 1 at the eye.
var _raised := 0.0
var _since_fired := INF
## How long the player works on it now, and how much of that is left, in seconds.
var _works_for := 0.0
var _left := 0.0


func _init() -> void:
	var body := MeshInstance3D.new()
	body.mesh = _build_body()
	add_child(body)
	var bolt := MeshInstance3D.new()
	bolt.mesh = _build_bolt()
	_bolt.position = Vector3(0.0, -0.035, 0.13)
	_bolt.add_child(bolt)
	add_child(_bolt)
	_clip.mesh = _build_clip()
	add_child(_clip)
	var ball := SphereMesh.new()
	ball.radius = 0.06
	ball.height = 0.12
	var glows := StandardMaterial3D.new()
	glows.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	glows.albedo_color = Gunfire.FLASH
	ball.material = glows
	_flash.mesh = ball
	_flash.position = Vector3(0.0, -0.045, FRONT_SIGHT - 0.1)
	add_child(_flash)
	for part: GeometryInstance3D in [body, bolt, _clip, _flash]:
		part.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF


func kick() -> void:
	_since_fired = 0.0


## Moves it on by this much time. `left` is how long the player still works the bolt or loads.
func show_it(delta: float, at_the_eye: bool, left: float, sway: Vector2) -> void:
	_since_fired += delta
	if left > _left:
		_works_for = left
	_left = left
	var done := 1.0 - left / _works_for if left > 0.0 else 1.0
	var loads := _works_for > 2.5 and left > 0.0
	_raised = move_toward(_raised, 1.0 if at_the_eye and not loads else 0.0, delta / RAISES_IN)
	var up := smoothstep(0.0, 1.0, _raised)
	# Down at once, and up again at the end.
	var lowered := minf(done * 8.0, (1.0 - done) * 8.0) if loads else 0.0
	lowered = clampf(lowered, 0.0, 1.0)
	var bolting := _bolt_at(done, loads)
	position = AT_THE_HIP.lerp(AT_THE_EYE, up) + LOWERED * lowered + Vector3(sway.x, sway.y, 0.0) * (1.0 - up)
	# The handle would hide everything if the rifle stayed up.
	position.y -= BOLT_LOWERS * bolting.x * up
	rotation = TILTED * lowered + Vector3(0.0, 0.03, 0.05) * (1.0 - up) + Vector3(0.0, 0.0, 0.08) * bolting.y
	if _since_fired < KICKS_FOR:
		var kicked := (1.0 - _since_fired / KICKS_FOR) ** 2.0
		position.z += KICK * kicked
		rotation.x += 0.06 * kicked
	_flash.visible = _since_fired < FLASH_LASTS
	_bolt.rotation.z = BOLT_TURNS * bolting.x
	_bolt.position.z = 0.13 + BOLT_TRAVELS * bolting.y
	_clip.visible = loads and done > 0.2 and done < 0.75
	_clip.position = Vector3(0.0, -0.035 + 0.09 * (1.0 - smoothstep(0.3, 0.7, done)), 0.05)


## How far the bolt is turned and drawn back at this part of the work, each from 0 to 1.
func _bolt_at(done: float, loads: bool) -> Vector2:
	if done >= 1.0:
		return Vector2.ZERO
	# To load a clip it stays open for most of the time.
	var opens := 0.12 if loads else 0.35
	var shuts := 0.8 if loads else 0.5
	var turned := smoothstep(opens - 0.1, opens, done) - smoothstep(0.88, 0.97, done)
	var back := smoothstep(opens, opens + 0.12, done) - smoothstep(shuts, shuts + 0.15, done)
	return Vector2(turned, back)


func _build_body() -> ArrayMesh:
	var surface := LowPoly.begin()
	# The butt, dropping away from the line of sight, and its plate.
	for part in 6:
		var back := 0.2 + part * 0.05
		LowPoly.add_box(surface, Vector3(0.0, -0.085 - part * 0.009, back), Vector3(0.04, 0.06 + part * 0.011, 0.052), BIRCH if part else DARK_BIRCH)
	LowPoly.add_box(surface, Vector3(0.0, -0.135, 0.485), Vector3(0.042, 0.125, 0.012), STEEL)
	# The receiver with the magazine and the trigger under it.
	LowPoly.add_box(surface, Vector3(0.0, -0.075, 0.08), Vector3(0.044, 0.042, 0.24), BIRCH)
	LowPoly.add_box(surface, Vector3(0.0, -0.046, 0.05), Vector3(0.032, 0.022, 0.16), STEEL)
	LowPoly.add_box(surface, Vector3(0.0, -0.125, 0.02), Vector3(0.022, 0.07, 0.075), STEEL)
	LowPoly.add_box(surface, Vector3(0.0, -0.13, 0.11), Vector3(0.012, 0.006, 0.07), STEEL)
	LowPoly.add_box(surface, Vector3(0.0, -0.112, 0.1), Vector3(0.006, 0.03, 0.006), BRIGHT_STEEL)
	# The stock in two parts under the barrel, the guard on top, and the hinged cap at their end.
	LowPoly.add_box(surface, Vector3(0.0, -0.072, -0.16), Vector3(0.042, 0.04, 0.26), BIRCH)
	LowPoly.add_box(surface, Vector3(0.0, -0.07, -0.38), Vector3(0.037, 0.035, 0.18), DARK_BIRCH)
	LowPoly.add_box(surface, Vector3(0.0, -0.045, -0.26), Vector3(0.032, 0.02, 0.38), BIRCH)
	LowPoly.add_box(surface, Vector3(0.0, -0.06, -0.33), Vector3(0.044, 0.056, 0.014), STEEL)
	LowPoly.add_box(surface, Vector3(0.0, -0.06, -0.485), Vector3(0.042, 0.054, 0.035), STEEL)
	LowPoly.add_box(surface, Vector3(0.0, -0.045, -0.56), Vector3(0.017, 0.017, 0.24), STEEL)
	# The rear sight: a notch on a ramp.
	LowPoly.add_box(surface, Vector3(0.0, -0.026, -0.03), Vector3(0.022, 0.014, 0.09), STEEL)
	LowPoly.add_box(surface, Vector3(0.0, -0.013, 0.0), Vector3(0.0164, 0.014, 0.004), STEEL)
	for side: float in [-1.0, 1.0]:
		LowPoly.add_box(surface, Vector3(0.0064 * side, -0.003, 0.0), Vector3(0.0036, 0.008, 0.004), STEEL)
		# The upright ears beside the front sight, which gave the rifle its name: the spitz.
		LowPoly.add_box(surface, Vector3(0.0105 * side, -0.014, FRONT_SIGHT), Vector3(0.003, 0.034, 0.016), STEEL)
		LowPoly.add_box(surface, Vector3(0.0125 * side, 0.007, FRONT_SIGHT), Vector3(0.003, 0.012, 0.012), STEEL)
	LowPoly.add_box(surface, Vector3(0.0, -0.033, FRONT_SIGHT), Vector3(0.024, 0.008, 0.02), STEEL)
	LowPoly.add_box(surface, Vector3(0.0, -0.015, FRONT_SIGHT), Vector3(0.0028, 0.03, 0.008), STEEL)
	# The hands in their mittens, and the sleeves of the snowsuit.
	LowPoly.add_box(surface, Vector3(-0.012, -0.105, -0.2), Vector3(0.075, 0.05, 0.1), MITTEN)
	LowPoly.add_box(surface, Vector3(-0.075, -0.17, -0.09), Vector3(0.1, 0.1, 0.2), ManMesh.SNOWSUIT)
	LowPoly.add_box(surface, Vector3(0.012, -0.115, 0.2), Vector3(0.07, 0.07, 0.09), MITTEN)
	LowPoly.add_box(surface, Vector3(0.05, -0.19, 0.31), Vector3(0.1, 0.11, 0.18), ManMesh.SNOWSUIT)
	return LowPoly.finish(surface)


## The bolt lies along its axis, with its straight handle to the right.
func _build_bolt() -> ArrayMesh:
	var surface := LowPoly.begin()
	LowPoly.add_box(surface, Vector3.ZERO, Vector3(0.018, 0.018, 0.12), BRIGHT_STEEL)
	LowPoly.add_box(surface, Vector3(0.0, 0.0, 0.07), Vector3(0.022, 0.022, 0.025), STEEL)
	LowPoly.add_box(surface, Vector3(0.03, 0.0, -0.01), Vector3(0.045, 0.009, 0.009), BRIGHT_STEEL)
	LowPoly.add_box(surface, Vector3(0.057, 0.0, -0.01), Vector3(0.013, 0.013, 0.013), BRIGHT_STEEL)
	return LowPoly.finish(surface)


## Five rounds one above the other.
func _build_clip() -> ArrayMesh:
	var surface := LowPoly.begin()
	for round_ in WarSession.magazine():
		var height := round_ * 0.0125
		LowPoly.add_box(surface, Vector3(0.0, height, 0.0), Vector3(0.011, 0.011, 0.05), BRASS)
		LowPoly.add_box(surface, Vector3(0.0, height, -0.037), Vector3(0.007, 0.007, 0.026), BRIGHT_STEEL)
	LowPoly.add_box(surface, Vector3(0.0, 0.025, 0.026), Vector3(0.013, 0.064, 0.004), STEEL)
	return LowPoly.finish(surface)
