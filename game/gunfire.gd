class_name Gunfire
extends Node3D
## Muzzle flashes, tracers and the shells of tanks where they burst.

const FIRE := Color(1.0, 0.45, 0.08)
const FLASH := Color(1.0, 0.72, 0.32)
const SMOKE := Color(0.42, 0.42, 0.44)
const POWDER := Color(0.75, 0.77, 0.8)
const IRON := Color(0.2, 0.22, 0.18)
## As the war counts them.
const MACHINE_GUN := 1
const CANNON := 2
const CHARGE := 3
const GRENADE := 4
## How long the fuse of a grenade burns, how long it flies, how high it goes for each metre, and how big it
## is drawn.
const FUSE := 5.0
const THROWN_FOR := 1.6
const THROWN_UP := 0.22
const GRENADE_SIZE := 0.09
## Numbers for each shot.
const ROW := 8
## Numbers for each place where a bullet struck: where, how long ago, and 0 for snow, 1 for wood, 2 for steel.
const LANDING := 5
const SNOW := Color(0.95, 0.96, 1.0)
const SPLINTERS := Color(0.45, 0.36, 0.26)
const STEEL := 2
## How long what a bullet throws up is seen, in seconds, and how high and wide it gets, in metres.
const THROWS_UP_FOR := 0.7
const THROWN_HIGH := 0.9
const THROWN_WIDE := 0.35
## In seconds.
const FLIES_FOR := 0.16
const FLASH_LASTS := 0.07
const BURSTS_FOR := 0.16
const SMOKE_LASTS := 2.6
## The breath of smoke in front of a muzzle.
const POWDER_LASTS := 0.7
const ROUNDS := 6
const BETWEEN_ROUNDS := 0.09
## How long a tracer is, as part of its way.
const TRACER := 0.3
## A tracer is at least this part of the height of the picture wide, so that it can be seen.
const WIDE := 0.002

var _tracers := MultiMeshInstance3D.new()
var _puffs := Puffs.new()
var _grenades := MultiMeshInstance3D.new()


func _init() -> void:
	var tracer := BoxMesh.new()
	tracer.material = _of(FIRE, BaseMaterial3D.SHADING_MODE_UNSHADED)
	var meshes: Array[Mesh] = [tracer, _ball(IRON)]
	var all: Array[MultiMeshInstance3D] = [_tracers, _grenades]
	for index in all.size():
		all[index].multimesh = MultiMesh.new()
		all[index].multimesh.transform_format = MultiMesh.TRANSFORM_3D
		all[index].multimesh.mesh = meshes[index]
		all[index].cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		add_child(all[index])
	add_child(_puffs)


func light_up(light: Color, haze: Vector2) -> void:
	_puffs.light_up(light, haze)


## Draws the shots as `WarSession.gunfire` gives them, for a camera that shows this many metres.
func show_shots(shots: PackedFloat32Array, landings: PackedFloat32Array, shown: float) -> void:
	var tracers: Array[Transform3D] = []
	var grenades: Array[Transform3D] = []
	var wide := shown * WIDE
	_puffs.clear()
	for row in range(0, shots.size(), ROW):
		var from := Vector3(shots[row], shots[row + 1], shots[row + 2])
		var to := Vector3(shots[row + 3], shots[row + 4], shots[row + 5])
		var age := shots[row + 6]
		var weapon := int(shots[row + 7])
		if weapon == CHARGE:
			_burst(to, age, 1.4)
			continue
		if weapon == GRENADE:
			if age < FUSE:
				var part := minf(age / THROWN_FOR, 1.0)
				var high := 4.0 * THROWN_UP * from.distance_to(to) * part * (1.0 - part)
				grenades.append(_sized(from.lerp(to, part) + Vector3.UP * high, maxf(wide, GRENADE_SIZE)))
			_burst(to, age - FUSE, 1.2)
			continue
		var is_cannon := weapon == CANNON
		var size := maxf(wide * 3.0, 1.3 if is_cannon else 0.3)
		for shot in ROUNDS if weapon == MACHINE_GUN else 1:
			var since := age - shot * BETWEEN_ROUNDS
			if since < 0.0:
				break
			# A burst sweeps from side to side.
			var aside := (to - from).cross(Vector3.UP).normalized() * sin(shot * 2.4 + from.x) * 1.6
			var end := to + aside if weapon == MACHINE_GUN else to
			var muzzle := from + (end - from).normalized() * (3.0 if is_cannon else 0.8)
			var who := from.x * 0.7 + shot * 0.31
			if since < FLASH_LASTS * (2.0 if is_cannon else 1.0):
				_puffs.add(muzzle, Vector2.ONE * size, FLASH, who, 1.0)
			if since < POWDER_LASTS and (shot == 0 or shot == ROUNDS - 1):
				var part := since / POWDER_LASTS
				var powder := Color(POWDER, (0.5 if is_cannon else 0.28) * (1.0 - part))
				_puffs.add(muzzle + Vector3(part * 0.5, part * 0.5, 0.0), Vector2.ONE * size * (0.8 + 2.2 * part), powder, who)
			if since < FLIES_FOR:
				tracers.append(_tracer(from, end, since / FLIES_FOR, maxf(wide, 0.2 if is_cannon else 0.05)))
		if is_cannon:
			_burst(to, age - FLIES_FOR, 1.8)
	for row in range(0, landings.size(), LANDING):
		_strike(Vector3(landings[row], landings[row + 1], landings[row + 2]), landings[row + 3], int(landings[row + 4]), wide)
	_place(_tracers.multimesh, tracers)
	_puffs.show_them()
	_place(_grenades.multimesh, grenades)


## What a bullet throws up. Steel only sparks.
func _strike(at: Vector3, since: float, into: int, wide: float) -> void:
	var who := at.x * 0.7 + at.z * 0.3
	if into == STEEL:
		if since < FLASH_LASTS:
			_puffs.add(at, Vector2.ONE * maxf(wide, 0.12), FLASH, who, 1.0)
		return
	if since >= THROWS_UP_FOR:
		return
	var part := since / THROWS_UP_FOR
	var high := THROWN_HIGH * sqrt(part) if into == 0 else 0.0
	var size := maxf(wide * 2.0, 0.12 + THROWN_WIDE * part)
	_puffs.add(at + Vector3.UP * high / 2.0, Vector2(size, size + high / 2.0), Color(SNOW if into == 0 else SPLINTERS, 0.9 * (1.0 - part)), who)


func _burst(at: Vector3, since: float, size: float) -> void:
	if since < 0.0:
		return
	var who := at.x * 0.7 + at.z * 0.3
	if since < BURSTS_FOR:
		_puffs.add(at, Vector2.ONE * size * 1.3, FLASH, who, 1.0)
	if since < SMOKE_LASTS:
		var part := since / SMOKE_LASTS
		for puff in 3:
			var aside := Vector3.RIGHT.rotated(Vector3.UP, puff * TAU / 3.0 + who) * size * 0.5
			var smoke := Color(SMOKE, 0.75 * (1.0 - part))
			_puffs.add(at + aside + Vector3.UP * (since * 1.4 + puff * 0.4), Vector2.ONE * size * (0.8 + 1.3 * part), smoke, who + puff * 0.37)


func _tracer(from: Vector3, to: Vector3, part: float, wide: float) -> Transform3D:
	var tail := from.lerp(to, maxf(0.0, part - TRACER))
	var head := from.lerp(to, part + 0.02)
	var along := head - tail
	# Someone right below the muzzle is shot straight down.
	var up := Vector3.RIGHT if along.cross(Vector3.UP).is_zero_approx() else Vector3.UP
	return Transform3D(Basis.looking_at(along, up).scaled_local(Vector3(wide, wide, along.length())), (tail + head) / 2.0)


func _sized(at: Vector3, size: float) -> Transform3D:
	return Transform3D(Basis.from_scale(Vector3.ONE * size), at)


func _ball(color: Color) -> SphereMesh:
	var ball := SphereMesh.new()
	ball.radius = 1.0
	ball.height = 2.0
	ball.radial_segments = 7
	ball.rings = 4
	ball.material = _of(color, BaseMaterial3D.SHADING_MODE_PER_PIXEL)
	return ball


func _of(color: Color, shading: BaseMaterial3D.ShadingMode) -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	material.shading_mode = shading
	# Fire is seen from far off in the dark.
	material.disable_fog = shading == BaseMaterial3D.SHADING_MODE_UNSHADED
	material.albedo_color = color
	return material


func _place(copies: MultiMesh, transforms: Array[Transform3D]) -> void:
	copies.instance_count = transforms.size()
	for index in transforms.size():
		copies.set_instance_transform(index, transforms[index])
