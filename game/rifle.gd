class_name Rifle
extends Node3D
## The weapon in the hands of the player, seen over its sights or from the hip. It points along -z, and its
## origin is the notch of the rear sight. In metres.

const BRASS := Color(0.75, 0.56, 0.24)
## Rounds in a clip.
const CLIP := 5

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
## An automatic weapon kicks less with each round, because the next one follows at once.
const AUTOMATIC_KICK := 0.018

var _body := MeshInstance3D.new()
var _arm := ""
var _bodies: Dictionary[String, ArrayMesh] = {}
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
	add_child(_body)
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
	add_child(_flash)
	for part: GeometryInstance3D in [_body, bolt, _clip, _flash]:
		part.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF


## Puts this weapon in the player's hands.
func is_a(arm: String) -> void:
	if arm == _arm:
		return
	_arm = arm
	if not arm in _bodies:
		_bodies[arm] = ArmMesh.build(arm)
	_body.mesh = _bodies[arm]
	_bolt.visible = _has_a_bolt()
	_flash.position = Vector3(0.0, -0.045, ArmMesh.MUZZLES[arm])
	_since_fired = INF


## Whether it is worked by hand after each round and loaded with clips.
func _has_a_bolt() -> bool:
	return _arm in ["m27", "mosin"]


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
	var bolting := _bolt_at(done, loads) if _has_a_bolt() else Vector2.ZERO
	position = AT_THE_HIP.lerp(AT_THE_EYE, up) + LOWERED * lowered + Vector3(sway.x, sway.y, 0.0) * (1.0 - up)
	# The handle would hide everything if the rifle stayed up.
	position.y -= BOLT_LOWERS * bolting.x * up
	rotation = TILTED * lowered + Vector3(0.0, 0.03, 0.05) * (1.0 - up) + Vector3(0.0, 0.0, 0.08) * bolting.y
	if _since_fired < KICKS_FOR:
		var kicked := (1.0 - _since_fired / KICKS_FOR) ** 2.0
		position.z += (KICK if _has_a_bolt() else AUTOMATIC_KICK) * kicked
		rotation.x += (0.06 if _has_a_bolt() else 0.01) * kicked
	_flash.visible = _since_fired < FLASH_LASTS
	_bolt.rotation.z = BOLT_TURNS * bolting.x
	_bolt.position.z = 0.13 + BOLT_TRAVELS * bolting.y
	_clip.visible = _has_a_bolt() and loads and done > 0.2 and done < 0.75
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


## The bolt lies along its axis, with its straight handle to the right.
func _build_bolt() -> ArrayMesh:
	var surface := LowPoly.begin()
	LowPoly.add_box(surface, Vector3.ZERO, Vector3(0.018, 0.018, 0.12), ArmMesh.BRIGHT_STEEL)
	LowPoly.add_box(surface, Vector3(0.0, 0.0, 0.07), Vector3(0.022, 0.022, 0.025), ArmMesh.STEEL)
	LowPoly.add_box(surface, Vector3(0.03, 0.0, -0.01), Vector3(0.045, 0.009, 0.009), ArmMesh.BRIGHT_STEEL)
	LowPoly.add_box(surface, Vector3(0.057, 0.0, -0.01), Vector3(0.013, 0.013, 0.013), ArmMesh.BRIGHT_STEEL)
	return LowPoly.finish(surface)


## Five rounds one above the other.
func _build_clip() -> ArrayMesh:
	var surface := LowPoly.begin()
	for round_ in CLIP:
		var height := round_ * 0.0125
		LowPoly.add_box(surface, Vector3(0.0, height, 0.0), Vector3(0.011, 0.011, 0.05), BRASS)
		LowPoly.add_box(surface, Vector3(0.0, height, -0.037), Vector3(0.007, 0.007, 0.026), ArmMesh.BRIGHT_STEEL)
	LowPoly.add_box(surface, Vector3(0.0, 0.025, 0.026), Vector3(0.013, 0.064, 0.004), ArmMesh.STEEL)
	return LowPoly.finish(surface)
