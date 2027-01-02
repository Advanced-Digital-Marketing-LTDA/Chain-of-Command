class_name Sounds
extends Node3D
## Everything that can be heard. Shots and shells sound where they are, later the further off they are.
## art/sounds.py makes the sounds.

## The engine has stopped playing anything, which it can't start again. It does so when the sound output that
## was in use goes away.
signal lost
## A shell or a grenade has burst close to the player, where 1 is right next to them.
signal burst_beside(near: float)

const FOLDER := "res://sounds/%s.ogg"
## In metres a second.
const TRAVELS := 320.0
## The fight can be heard up to this speed. Faster, it would be one long noise.
const HEARD_UP_TO := 1
## How many shots and shells can sound at once.
const VOICES := 40
## Beyond this many metres a sound is only its deep notes and its echo.
const FAR := 130.0
## A bullet is heard that flies past this close, in metres, if it comes from at least this far.
const FLIES_PAST := 4.0
const COMES_FROM := 25.0
## How loud each is, as how many metres off it is as loud as it was recorded, and in how many versions it is
## there.
const CARRIES: Dictionary[String, float] = {
	"rifle": 9.0, "burst": 11.0, "cannon": 28.0, "explosion": 34.0, "grenade": 16.0, "whiz": 3.0,
}
const VERSIONS := 3
## How loud the loudest of them are, in decibels, so that many can sound at once.
const LOUDEST := -3.0
const STEPS := 5
## Up to how many metres off a shell and a grenade shake whoever hears them.
const SHAKES_WITHIN: Dictionary[String, float] = {"explosion": 45.0, "grenade": 18.0}
## Ears ring after that, and everything else sounds dull until they have stopped: how long at most, in seconds,
## and the highest note that is heard at first and in the end.
const EARS := "Ears"
const RINGS_FOR := 7.0
const DULL := 350.0
const CLEAR := 20500.0
## The engine mixes sound many times a second, unless it has stopped for good. In seconds.
const LOST_AFTER := 3.0
## In seconds.
const ROUNDED := 0.00001
## Those that sound different from far away.
const FROM_FAR: Array[String] = ["rifle", "burst", "cannon", "explosion"]
const WEAPONS: Dictionary[int, String] = {0: "rifle", 1: "burst", 2: "cannon", 3: "grenade", 4: "grenade"}
## How far the engines of tanks, trucks and aircraft carry, and how many of each are heard, the nearest ones first.
const ENGINES: Dictionary[String, float] = {"tank": 9.0, "truck": 4.0, "plane": 70.0}
const ENGINES_HEARD := 3
const NO_ENGINES := {"tank": [], "truck": [], "plane": []}
## The wind, and the guns of the rest of the front, in decibels.
const ALWAYS: Dictionary[String, float] = {"wind": -21.0, "front": -17.0}
## How loud the player's own things are, in decibels.
const OWN: Dictionary[String, float] = {
	"rifle": -5.0, "round": -6.0, "bolt": -13.0, "clip": -13.0, "one_round": -13.0, "magazine": -13.0, "step": -21.0,
	"telephone": -14.0, "ringing": -16.0,
}

## How many have been heard since the start, by name.
var heard: Dictionary[String, int] = {}

var _ears := AudioListener3D.new()
var _voices: Array[AudioStreamPlayer3D] = []
var _engines: Dictionary[String, Array] = {}
var _always: Array[AudioStreamPlayer] = []
var _own := AudioStreamPlayer.new()
## What has been fired but hasn't been heard yet: its name, where it is and in how many seconds it arrives.
var _under_way: Array[Dictionary] = []
var _heard_until := 0.0
var _is_lost := false
## From 1 right after a shell to 0.
var _deaf := 0.0
var _dulls := AudioEffectLowPassFilter.new()


func _init() -> void:
	_have_ears()
	add_child(_ears)
	for _index in VOICES:
		_voices.append(_voice())
	for engine in ENGINES:
		_engines[engine] = []
		for _index in ENGINES_HEARD:
			var voice := _voice()
			voice.stream = _loop(engine)
			voice.unit_size = ENGINES[engine]
			_engines[engine].append(voice)
	for name_ in ALWAYS:
		var always := AudioStreamPlayer.new()
		always.bus = EARS
		always.stream = _loop(name_)
		always.volume_db = ALWAYS[name_]
		_always.append(always)
		add_child(always)
	_own.stream = AudioStreamPolyphonic.new()
	add_child(_own)


func _ready() -> void:
	# Many at once would be louder than what a speaker can play.
	if AudioServer.get_bus_effect_count(0) == 0:
		AudioServer.add_bus_effect(0, AudioEffectHardLimiter.new())


## Whatever can be dulled goes through here.
func _have_ears() -> void:
	var bus := AudioServer.get_bus_index(EARS)
	if bus == -1:
		bus = AudioServer.bus_count
		AudioServer.add_bus()
		AudioServer.set_bus_name(bus, EARS)
	else:
		AudioServer.remove_bus_effect(bus, 0)
	AudioServer.add_bus_effect(bus, _dulls)
	_hears_again(0.0)


func _hears_again(passed: float) -> void:
	_deaf = move_toward(_deaf, 0.0, passed / RINGS_FOR)
	_dulls.cutoff_hz = CLEAR * pow(DULL / CLEAR, _deaf)


## The ears of the player ring, where 1 is the worst.
func ring(near: float) -> void:
	if near > _deaf:
		_own.get_stream_playback().play_stream(load(FOLDER % "ringing"), 0.0, OWN["ringing"] + linear_to_db(near))
		_count("ringing")
	_deaf = maxf(_deaf, near)


func _process(delta: float) -> void:
	_hears_again(delta)
	_notice_silence(AudioServer.get_time_since_last_mix())


func _notice_silence(lasts: float) -> void:
	if not _is_lost and lasts > LOST_AFTER:
		_is_lost = true
		lost.emit()


## The player hears from here.
func listen(from: Transform3D) -> void:
	_ears.global_transform = from
	_ears.make_current()


## Something of the player's own, right where they are.
func play_own(name_: String) -> void:
	var file := name_
	if name_ == "step":
		file = "step_%d" % (randi() % STEPS)
	elif name_ in ["rifle", "round"]:
		file = "%s_%d" % [name_, randi() % VERSIONS]
	_own.get_stream_playback().play_stream(load(FOLDER % file), 0.0, OWN[name_], randf_range(0.96, 1.04))
	_count(name_)


## Nothing of an earlier fight is left, because the player is somewhere else or at another time.
func begin(war: WarSession) -> void:
	fall_silent()
	_heard_until = war.seconds()
	for always in _always:
		always.play()
	_own.play()


## Without a war, only the wind is always there.
func begin_a_walk() -> void:
	fall_silent()
	_always[ALWAYS.keys().find("wind")].play()
	_own.play()


func fall_silent() -> void:
	_deaf = 0.0
	_under_way.clear()
	for voice in _voices:
		voice.stop()
	for always in _always:
		always.stop()
	_own.stop()
	_run_engines(NO_ENGINES)


## Makes heard what has happened since the last time.
func hear(war: WarSession, view: BattlefieldView, delta: float) -> void:
	var now := war.seconds()
	# The clock of the war starts from 0 again each hour.
	var passed := fposmod(now - _heard_until, 3600.0)
	_heard_until = now
	var heard_now := war.speed() <= HEARD_UP_TO
	var is_still := war.is_paused() or not heard_now
	for voice in _voices:
		voice.stream_paused = is_still
	_run_engines(NO_ENGINES if is_still else view.engines)
	if not heard_now:
		_under_way.clear()
	if is_still:
		return
	_hear_shots(view.gunfire, passed)
	for burst in view.bursts:
		if _is_new(burst.w, passed):
			_send("explosion", Vector3(burst.x, burst.y, burst.z))
	_arrive(delta)


## Whether something this old hasn't been heard before. Ages are rounded, so that one which was new at the
## last moment may seem a tiny bit younger than it is.
func _is_new(age: float, passed: float) -> bool:
	return age < passed - ROUNDED


func _hear_shots(shots: PackedFloat32Array, passed: float) -> void:
	for row in range(0, shots.size(), Gunfire.ROW):
		var weapon := int(shots[row + 7])
		var age := shots[row + 6] - (Gunfire.FUSE if weapon == Gunfire.GRENADE else 0.0)
		if age < 0.0 or not _is_new(age, passed):
			continue
		var from := Vector3(shots[row], shots[row + 1], shots[row + 2])
		var to := Vector3(shots[row + 3], shots[row + 4], shots[row + 5])
		var bursts_there := weapon in [Gunfire.CHARGE, Gunfire.GRENADE]
		_send(WEAPONS[weapon], to if bursts_there else from)
		if weapon == Gunfire.CANNON:
			_send("grenade", to)
		elif not bursts_there:
			_fly_past(from, to)


func _fly_past(from: Vector3, to: Vector3) -> void:
	var here := _ears.global_position
	var nearest := Geometry3D.get_closest_point_to_segment(here, from, to)
	if nearest.distance_to(here) < FLIES_PAST and nearest.distance_to(from) > COMES_FROM:
		# It is faster than its own shot.
		_under_way.append({"name": "whiz", "at": nearest, "in": 0.0})


func _send(name_: String, at: Vector3) -> void:
	_under_way.append({"name": name_, "at": at, "in": at.distance_to(_ears.global_position) / TRAVELS})


func _arrive(delta: float) -> void:
	var late: Array[Dictionary] = []
	for sound in _under_way:
		sound["in"] -= delta
		if sound["in"] > 0.0:
			late.append(sound)
		else:
			_sound(sound["name"], sound["at"])
	_under_way = late


## Plays it if there is a free voice, or one that plays something further off.
func _sound(name_: String, at: Vector3) -> void:
	var here := _ears.global_position
	var free: AudioStreamPlayer3D = null
	for voice in _voices:
		if not voice.playing:
			free = voice
			break
		if free == null or _loudness(voice, here) < _loudness(free, here):
			free = voice
	var distance := at.distance_to(here)
	if name_ in SHAKES_WITHIN and distance < SHAKES_WITHIN[name_]:
		burst_beside.emit(1.0 - distance / SHAKES_WITHIN[name_])
	if free.playing and _loudness(free, here) >= CARRIES[name_] / maxf(distance, 1.0):
		return
	var is_far := name_ in FROM_FAR and distance > FAR
	free.stream = load(FOLDER % ("%s%s_%d" % [name_, "_far" if is_far else "", randi() % VERSIONS]))
	free.unit_size = CARRIES[name_]
	free.position = at
	free.pitch_scale = randf_range(0.94, 1.06)
	free.play()
	_count(name_)


func _loudness(voice: AudioStreamPlayer3D, here: Vector3) -> float:
	return voice.unit_size / maxf(voice.position.distance_to(here), 1.0)


func _run_engines(places: Dictionary) -> void:
	var here := _ears.global_position
	for engine in _engines:
		var nearest := Array(places[engine]).duplicate()
		nearest.sort_custom(func(a: Vector3, b: Vector3) -> bool: return a.distance_squared_to(here) < b.distance_squared_to(here))
		for index in ENGINES_HEARD:
			var voice: AudioStreamPlayer3D = _engines[engine][index]
			if index >= nearest.size():
				voice.stop()
				continue
			voice.position = nearest[index]
			if not voice.playing:
				# No two engines run alike.
				voice.pitch_scale = 0.92 + 0.08 * index
				voice.play(randf() * 5.0)


func _count(name_: String) -> void:
	heard[name_] = heard.get(name_, 0) + 1


func _voice() -> AudioStreamPlayer3D:
	var voice := AudioStreamPlayer3D.new()
	voice.bus = EARS
	voice.attenuation_filter_cutoff_hz = 20500.0
	voice.volume_db = LOUDEST
	voice.max_db = LOUDEST
	add_child(voice)
	return voice


func _loop(name_: String) -> AudioStreamOggVorbis:
	var sound: AudioStreamOggVorbis = load(FOLDER % name_)
	sound.loop = true
	return sound
