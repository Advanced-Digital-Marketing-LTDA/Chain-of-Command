class_name FirstPerson
extends Camera3D
## The player's own eyes, and the rifle in front of them.

## Something of the player's own is heard, by the names of `Sounds`.
signal sounded(sound: String)

const SEES := 72.0
const OVER_THE_SIGHTS := 48.0
## Binoculars bring everything six times closer.
const THROUGH_BINOCULARS := 12.0
## How fast the view closes in, in degrees a second.
const CLOSES_IN := 220.0
## Radians for each pixel that the mouse moves while the view is `SEES` wide.
const TURNS := 0.0022
const STEEPEST := 1.35
## How fast the eyes go up and down, in metres a second, and how high they are of someone who has fallen.
const RISES := 2.5
const ON_THE_GROUND := 0.35
## How far the sights drift, as part of how far a shot may go astray, and how fast.
const DRIFTS := 0.35
const DRIFTS_FAST := 1.1
const KICKS_UP := 0.02
const KICKS_FOR := 0.3
## How far each round of an automatic weapon pushes the view up, in radians, and how fast it comes back.
const RECOILS := 0.006
const RECOVERS := 0.05
## Someone who bandages themselves looks down at their hands.
const BANDAGES_AT := -0.5
## How far off the player can point at the ground, in metres.
const POINTS_UP_TO := 600.0
## In metres.
const STEP := 0.98
## In seconds, for each round that is loaded without a clip.
const ONE_ROUND := 1.5
## Seconds without the mouse until someone on the march looks where they go, and how fast they turn there, as
## part of the way that is left in a second.
const LOOKS_AHEAD_AFTER := 1.5
const TURNS_AHEAD := 2.5

var heading := 0.0
var pitch := 0.0
var over_the_sights := false
var through_binoculars := false

var _rifle := Rifle.new()
var _since_fired := INF
var _eyes := 0.0
var _drifted := 0.0
var _was := Vector2.INF
var _walked := 0.0
var _since_turned := 0.0
var _recoiled := 0.0
var _bandages := 0.0
## How many sounds of loading are still to come.
var _loads := 0


func _init() -> void:
	near = 0.03
	far = BattlefieldView.AIRCRAFT_WITHIN
	fov = SEES
	add_child(_rifle)


## Looks where the player faces.
func begin(war: WarSession) -> void:
	heading = war.player_heading()
	pitch = 0.0
	over_the_sights = false
	through_binoculars = false
	_eyes = war.player_eyes()
	_was = war.player_spot()
	make_current()


func turn(by: Vector2) -> void:
	_since_turned = 0.0
	# The closer the view, the slower it turns.
	var turns := TURNS * fov / SEES
	heading = wrapf(heading - by.x * turns, -PI, PI)
	pitch = clampf(pitch - by.y * turns, -STEEPEST, STEEPEST)


## Everything that is drawn has moved by this much, as x and z.
func move_along(by: Vector2) -> void:
	_was += by


## Fires along the middle of the view, drift included.
func fire(war: WarSession) -> void:
	if through_binoculars:
		return
	if not war.fire(rotation.y, rotation.x, over_the_sights):
		return
	_rifle.kick()
	sounded.emit("rifle" if _rifle.has_a_bolt() else "round")
	if _rifle.has_a_bolt() and not war.is_loading():
		sounded.emit("bolt")
	_since_fired = 0.0
	_recoiled += RECOILS if war.is_automatic() else 0.0


## Throws a grenade along the middle of the view. The higher it is, the further the grenade flies.
func throw_grenade(war: WarSession) -> void:
	war.throw_grenade(rotation.y, rotation.x)


## The way of someone who presses this to go right and back.
func way(run: Vector2) -> Vector2:
	return run.rotated(-heading)


## Where the player looks at the ground, as x and z, or INF if they look at the sky.
func looked_at() -> Vector2:
	var along := -global_basis.z
	for metres in range(1, int(POINTS_UP_TO)):
		var at := position + along * metres
		if at.y <= WarSession.ground_height(Vector2(at.x, at.z)):
			return Vector2(at.x, at.z)
	return Vector2.INF


func show_war(war: WarSession, delta: float) -> void:
	var at := war.player_spot()
	var has_fallen := war.player_has_fallen()
	_eyes = move_toward(_eyes, ON_THE_GROUND if has_fallen else war.player_eyes(), RISES * delta)
	var steps := floori(_walked / STEP)
	_walked += at.distance_to(_was) if _was.distance_to(at) < 5.0 else 0.0
	if floori(_walked / STEP) > steps:
		sounded.emit("step")
	_since_turned += delta
	if war.marches_to() and _since_turned > LOOKS_AHEAD_AFTER and at.distance_to(_was) > 0.001:
		var ahead := atan2(_was.x - at.x, _was.y - at.y)
		heading = lerp_angle(heading, ahead, 1.0 - exp(-TURNS_AHEAD * delta))
	_was = at
	var bob := sin(_walked * 3.2) * 0.02
	position = Vector3(at.x, WarSession.ground_height(at) + _eyes + bob, at.y)
	if not war.is_paused():
		_drifted += delta * DRIFTS_FAST
		_since_fired += delta
	var drifts := war.goes_astray(true) * DRIFTS
	var drift := Vector2(sin(_drifted * 1.3), sin(_drifted * 2.1 + 1.0)) * drifts
	var kicked := KICKS_UP * maxf(0.0, 1.0 - _since_fired / KICKS_FOR)
	_recoiled = move_toward(_recoiled, 0.0, RECOVERS * delta)
	var bandages: bool = war.wounds().bandaging >= 0.0
	_bandages = move_toward(_bandages, 1.0 if bandages else 0.0, 3.0 * delta)
	var looks_up := lerpf(pitch + _recoiled, BANDAGES_AT, _bandages)
	rotation = Vector3(looks_up + drift.y + kicked, heading + drift.x, 0.6 if has_fallen else 0.0)
	var wanted := SEES
	if through_binoculars:
		wanted = THROUGH_BINOCULARS
	elif over_the_sights:
		wanted = OVER_THE_SIGHTS
	fov = move_toward(fov, wanted, CLOSES_IN * delta)
	_rifle.visible = not has_fallen and not through_binoculars and _bandages < 0.5
	_rifle.is_a(war.arm())
	var moves := 0.0 if war.is_paused() else delta
	_rifle.show_it(moves, over_the_sights, war.seconds_until_ready(), Vector2(bob, absf(bob)) * 0.4)
	_hear_the_loading(war)


## A magazine and a clip are heard once, single rounds one by one.
func _hear_the_loading(war: WarSession) -> void:
	if not war.is_loading():
		_loads = 0
		return
	var one_by_one := _rifle.has_a_bolt() and war.rounds() > 0
	var loads := ceili(war.seconds_until_ready() / ONE_ROUND) if one_by_one else 1
	if loads != _loads:
		_loads = loads
		sounded.emit("one_round" if one_by_one else "clip" if _rifle.has_a_bolt() else "magazine")
