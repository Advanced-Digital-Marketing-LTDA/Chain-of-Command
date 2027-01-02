class_name Rifle
extends Node3D
## The weapon in the hands of the player, seen over its sights or from the hip. It points along -z, and its
## origin is the notch of the rear sight. In metres.

## Where the muzzle is, by weapon.
const MUZZLES: Dictionary[String, float] = {
	"m27": -0.72,
	"mosin": -0.84,
	"svt38": -0.8,
	"suomi": -0.42,
	"lahti_saloranta": -0.76,
	"degtyarev": -0.8,
}
## Where the left hand holds it.
const HELD_AT := Vector3(0.0, -0.07, -0.2)
const SUOMI_HELD_AT := Vector3(0.0, -0.085, -0.02)
## The knob of the bolt, and where a thumb pushes the clip, from the middle of each.
const KNOB := Vector3(0.057, 0.0, -0.01)
const PUSHES_AT := Vector3(0.0, 0.058, 0.0)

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
const SMOKES_FOR := 0.6
const KICK := 0.05
## An automatic weapon kicks less with each round, because the next one follows at once.
const AUTOMATIC_KICK := 0.018

var _body := MeshInstance3D.new()
var _arm := ""
var _bodies: Dictionary[String, Mesh] = {}
var _bolt := Node3D.new()
var _clip := MeshInstance3D.new()
var _hands := Hands.new()
var _flash := Puffs.new()
var _flash_light := OmniLight3D.new()
## How far it is up, from 0 at the hip to 1 at the eye.
var _raised := 0.0
var _since_fired := INF
## Which way the flash of the last shot is turned, from 0 to 1.
var _turns := 0.0
## How long the player works on it now, and how much of that is left, in seconds.
var _works_for := 0.0
var _left := 0.0


func _init() -> void:
	add_child(_body)
	var bolt := MeshInstance3D.new()
	bolt.mesh = Models.held("rifle_bolt")
	_bolt.position = Vector3(0.0, -0.035, 0.13)
	_bolt.add_child(bolt)
	add_child(_bolt)
	_clip.mesh = Models.held("rifle_clip")
	add_child(_clip)
	add_child(_hands)
	add_child(_flash)
	_flash_light.light_color = Gunfire.FLASH
	_flash_light.light_energy = 2.5
	_flash_light.omni_range = 9.0
	_flash_light.hide()
	add_child(_flash_light)
	for part: GeometryInstance3D in [_body, bolt, _clip]:
		part.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF


## Puts this weapon in the player's hands.
func is_a(arm: String) -> void:
	if arm == _arm:
		return
	_arm = arm
	if not arm in _bodies:
		_bodies[arm] = Models.held(arm)
	_body.mesh = _bodies[arm]
	_bolt.visible = has_a_bolt()
	_flash_light.position = Vector3(0.0, 0.05, MUZZLES[arm] - 0.1)
	_since_fired = INF


## Whether it is worked by hand after each round and loaded with clips.
func has_a_bolt() -> bool:
	return _arm in ["m27", "mosin"]


func dress(temperature: float) -> void:
	_hands.dress(temperature)


func kick() -> void:
	_since_fired = 0.0
	_turns = randf()


## Moves it on by this much time. `left` is how long the player still works the bolt or loads, and `points` is
## how far the barrel is turned to the left and up from where the player looks.
func show_it(delta: float, at_the_eye: bool, left: float, sway: Vector2, points: Vector2) -> void:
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
	var bolting := _bolt_at(done, loads) if has_a_bolt() else Vector2.ZERO
	# It turns around the eye that looks over its sights, so that the front sight covers where the bullet goes.
	var turned := Basis.from_euler(Vector3(points.y, points.x, 0.0))
	position = AT_THE_HIP.lerp(turned * AT_THE_EYE, up) + LOWERED * lowered + Vector3(sway.x, sway.y, 0.0) * (1.0 - up)
	# The handle would hide everything if the rifle stayed up.
	position.y -= BOLT_LOWERS * bolting.x * up
	rotation = Vector3(points.y, points.x, 0.0) + TILTED * lowered + Vector3(0.0, 0.0, 0.05) * (1.0 - up) + Vector3(0.0, 0.0, 0.08) * bolting.y
	if _since_fired < KICKS_FOR:
		var kicked := (1.0 - _since_fired / KICKS_FOR) ** 2.0
		position.z += (KICK if has_a_bolt() else AUTOMATIC_KICK) * kicked
	_show_the_flash()
	_bolt.rotation.z = BOLT_TURNS * bolting.x
	_bolt.position.z = 0.13 + BOLT_TRAVELS * bolting.y
	_clip.visible = has_a_bolt() and loads and done > 0.2 and done < 0.75
	_clip.position = Vector3(0.0, -0.035 + 0.09 * (1.0 - smoothstep(0.3, 0.7, done)), 0.05)
	var place: Variant = null
	if _clip.visible:
		place = _clip.position + PUSHES_AT
	elif has_a_bolt() and left > Hands.REACHES_IN:
		place = _bolt.transform * KNOB
	_hands.hold(delta, SUOMI_HELD_AT if _arm == "suomi" else HELD_AT, place, loads and not has_a_bolt())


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


func _show_the_flash() -> void:
	_flash_light.visible = _since_fired < FLASH_LASTS
	_flash.clear()
	var muzzle := global_transform * Vector3(0.0, -0.045, MUZZLES[_arm] - 0.05)
	_flash.global_transform = Transform3D.IDENTITY
	if _since_fired < FLASH_LASTS:
		_flash.add(muzzle, Vector2.ONE * 0.1, Gunfire.FLASH, _turns, 1.0)
	if _since_fired < SMOKES_FOR:
		var part := _since_fired / SMOKES_FOR
		_flash.add(muzzle + Vector3.UP * 0.12 * part, Vector2.ONE * (0.06 + 0.26 * part), Color(Gunfire.POWDER, 0.3 * (1.0 - part)), _turns)
	_flash.show_them()
