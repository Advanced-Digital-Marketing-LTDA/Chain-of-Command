class_name FirstPerson
extends Camera3D
## The player's own eyes, and the rifle in front of them.

## Something of the player's own is heard, by the names of `Sounds`.
signal sounded(sound: String)
## The player has been hit.
signal was_hit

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
## How far the view shakes at worst under fire and beside a shell, in radians, how fast, and how long a shell
## shakes it, in seconds.
const TREMBLES := 0.012
const SHELL_SHAKES := 0.07
const SHAKES_AT := 21.0
const SHELL_LASTS := 1.2
## How far the head jerks down and to the side from a hit, in radians, and for how long, in seconds.
const FLINCHES := 0.14
const FLINCH_LASTS := 0.45
## How far someone whom a hit has knocked down lies on their side, in radians, and how fast they fall and get up,
## as part of it in a second.
const LIES_ASKEW := 0.5
const FALLS := 4.0
const GETS_UP := 1.5
## How far the view tilts for each metre that the player leans, in radians.
const LEANS_TILT := 0.45
## In seconds: how often the weather decides what the player wears on their hands.
const DRESSES_EVERY := 5.0

var heading := 0.0
var pitch := 0.0
var over_the_sights := false
var through_binoculars := false
## Whether the weapon lies on something, and whether the player wants to hold their breath.
var rests := false
var holds_breath := false

var _rifle := Rifle.new()
var _handling := WeaponHandling.new()
var _eyes := 0.0
var _was := Vector2.INF
var _walked := 0.0
var _since_turned := 0.0
var _bandages := 0.0
## What is left of the last shell that shook the view, from 1 to 0, and how long it has been shaking.
var _shaken := 0.0
var _shakes_for := 0.0
## How often the player has been hit, and what is left of their flinch from the last one, from 1 to 0.
var _hits := 0
var _flinches := 0.0
## How far the player has been knocked down, from 0 to 1.
var _lies := 0.0
## How far to the right the player's head is, in metres.
var _leans := 0.0
## How long ago the weather last decided what the player wears on their hands.
var _since_dressed := INF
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
	rests = false
	_handling = WeaponHandling.new()
	_eyes = war.player_eyes()
	_was = war.player_spot()
	_hits = war.wounds().hits
	_flinches = 0.0
	_lies = 0.0
	make_current()


func turn(by: Vector2) -> void:
	_since_turned = 0.0
	# The closer the view, the slower it turns.
	var turns := TURNS * fov / SEES
	var looked := pitch
	heading = wrapf(heading - by.x * turns, -PI, PI)
	pitch = clampf(pitch - by.y * turns, -STEEPEST, STEEPEST)
	_handling.turn(Vector2(-by.x * turns, pitch - looked))


## A shell has burst beside the player, where 1 is right next to them.
func is_shaken(near: float) -> void:
	_shaken = maxf(_shaken, near)


## How far the view is off at this moment, as turns to the left and up, and as a tilt.
func _shake(startled: float, moves: float) -> Vector3:
	_shaken = move_toward(_shaken, 0.0, moves / SHELL_LASTS)
	_shakes_for += moves
	var by := TREMBLES * startled + SHELL_SHAKES * _shaken * _shaken
	var at := _shakes_for * SHAKES_AT
	return Vector3(sin(at) + sin(at * 2.3), sin(at * 1.3 + 1.0) + sin(at * 2.9), sin(at * 0.9 + 2.0)) * by / 2.0


## Everything that is drawn has moved by this much, as x and z.
func move_along(by: Vector2) -> void:
	_was += by


## Which way the barrel points, as turns to the left from -z and up from the level.
func barrel() -> Vector2:
	var off := _handling.barrel()
	var along := -(basis * Basis.from_euler(Vector3(off.y, off.x, 0.0))).z
	return Vector2(atan2(-along.x, -along.z), asin(clampf(along.y, -1.0, 1.0)))


## Puts the weapon on what is here, or takes it up again. Returns whether there is something.
func rest(war: WarSession) -> bool:
	rests = not rests and war.can_rest()
	return rests or war.can_rest()


## Fires along the barrel, wherever it points at this moment.
func fire(war: WarSession) -> void:
	if through_binoculars:
		return
	var along := barrel()
	if not war.fire(along.x, along.y):
		return
	_rifle.kick()
	_handling.kick(war, over_the_sights, rests, randf())
	sounded.emit("rifle" if _rifle.has_a_bolt() else "round")
	if _rifle.has_a_bolt() and not war.is_loading():
		sounded.emit("bolt")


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
	var is_down := war.player_is_down()
	_eyes = move_toward(_eyes, ON_THE_GROUND if has_fallen else war.player_eyes(), RISES * delta * (2.0 if is_down else 1.0))
	var steps := floori(_walked / STEP)
	_walked += at.distance_to(_was) if _was.distance_to(at) < 5.0 else 0.0
	if floori(_walked / STEP) > steps:
		sounded.emit("step")
	_since_turned += delta
	if war.marches_to() and _since_turned > LOOKS_AHEAD_AFTER and at.distance_to(_was) > 0.001:
		var ahead := atan2(_was.x - at.x, _was.y - at.y)
		heading = lerp_angle(heading, ahead, 1.0 - exp(-TURNS_AHEAD * delta))
	_was = at
	var moves_on := not has_fallen
	var bob := sin(_walked * 3.2) * 0.02
	# The head goes to the side, and the view tilts with it.
	_leans = war.leans_by() if moves_on else 0.0
	var aside := Vector2(_leans, 0.0).rotated(-heading)
	position = Vector3(at.x + aside.x, WarSession.ground_height(at) + _eyes + bob, at.y + aside.y)
	var moves := 0.0 if war.is_paused() else delta
	rests = rests and war.can_rest()
	var follows := _handling.goes_on(moves, war, over_the_sights, rests, holds_breath and over_the_sights)
	heading = wrapf(heading + follows.x, -PI, PI)
	pitch = clampf(pitch + follows.y, -STEEPEST, STEEPEST)
	var wounds := war.wounds()
	_flinch(wounds.hits, moves)
	var bandages: bool = wounds.bandaging >= 0.0
	_bandages = move_toward(_bandages, 1.0 if bandages else 0.0, 3.0 * delta)
	var looks_up := lerpf(pitch, BANDAGES_AT, _bandages)
	# Whoever looks through binoculars holds them in the same hands.
	var shakes := _handling.barrel() if through_binoculars else Vector2.ZERO
	var shock := Vector3.ZERO if has_fallen else _shake(pow(war.startled(), UnderFire.FELT), moves)
	_lies = move_toward(_lies, 1.0 if is_down else 0.0, moves * (FALLS if is_down else GETS_UP))
	var jerk := FLINCHES * sin(_flinches * PI)
	rotation = Vector3(looks_up + shakes.y + shock.y - jerk, heading + shakes.x + shock.x, 0.6 if has_fallen else shock.z + jerk - _leans * LEANS_TILT + LIES_ASKEW * smoothstep(0.0, 1.0, _lies))
	var wanted := SEES
	if through_binoculars:
		wanted = THROUGH_BINOCULARS
	elif over_the_sights:
		wanted = OVER_THE_SIGHTS
	fov = move_toward(fov, wanted, CLOSES_IN * delta)
	_rifle.visible = not has_fallen and not is_down and not through_binoculars and _bandages < 0.5
	_rifle.is_a(war.arm())
	_since_dressed += delta
	if _since_dressed > DRESSES_EVERY:
		_since_dressed = 0.0
		_rifle.dress(war.weather().temperature)
	_rifle.show_it(moves, over_the_sights, war.seconds_until_ready(), Vector2(bob, absf(bob)) * 0.4, _handling.barrel())
	_hear_the_loading(war)


## A new hit jerks the head and throws the aim off.
func _flinch(hits: int, moves: float) -> void:
	_flinches = move_toward(_flinches, 0.0, moves / FLINCH_LASTS)
	if hits > _hits:
		_flinches = 1.0
		_handling.is_hit(randf())
		was_hit.emit()
	_hits = hits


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
