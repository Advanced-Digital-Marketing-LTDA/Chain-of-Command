class_name Gunfire
extends Node3D
## Muzzle flashes, tracers and the shells of tanks where they burst.

const FIRE := Color(1.0, 0.45, 0.08)
const FLASH := Color(1.0, 0.8, 0.35)
const SMOKE := Color(0.36, 0.35, 0.36)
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
## In seconds.
const FLIES_FOR := 0.16
const FLASH_LASTS := 0.07
const BURSTS_FOR := 0.16
const ROUNDS := 6
const BETWEEN_ROUNDS := 0.09
## How long a tracer is, as part of its way.
const TRACER := 0.3
## A tracer is at least this part of the height of the picture wide, so that it can be seen.
const WIDE := 0.002

var _tracers := MultiMeshInstance3D.new()
var _flashes := MultiMeshInstance3D.new()
var _smoke := MultiMeshInstance3D.new()
var _grenades := MultiMeshInstance3D.new()


func _init() -> void:
	var tracer := BoxMesh.new()
	tracer.material = _of(FIRE, BaseMaterial3D.SHADING_MODE_UNSHADED)
	var flash := _ball(FLASH, BaseMaterial3D.SHADING_MODE_UNSHADED)
	var puff := _ball(SMOKE, BaseMaterial3D.SHADING_MODE_PER_PIXEL)
	var meshes: Array[Mesh] = [tracer, flash, puff, _ball(IRON, BaseMaterial3D.SHADING_MODE_PER_PIXEL)]
	var all: Array[MultiMeshInstance3D] = [_tracers, _flashes, _smoke, _grenades]
	for index in all.size():
		all[index].multimesh = MultiMesh.new()
		all[index].multimesh.transform_format = MultiMesh.TRANSFORM_3D
		all[index].multimesh.mesh = meshes[index]
		all[index].cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		add_child(all[index])


## Draws the shots as `WarSession.gunfire` gives them, for a camera that shows this many metres.
func show_shots(shots: PackedFloat32Array, shown: float) -> void:
	var tracers: Array[Transform3D] = []
	var flashes: Array[Transform3D] = []
	var smoke: Array[Transform3D] = []
	var grenades: Array[Transform3D] = []
	var wide := shown * WIDE
	for row in range(0, shots.size(), ROW):
		var from := Vector3(shots[row], shots[row + 1], shots[row + 2])
		var to := Vector3(shots[row + 3], shots[row + 4], shots[row + 5])
		var age := shots[row + 6]
		var weapon := int(shots[row + 7])
		if weapon == CHARGE:
			_burst(to, age, 1.4, flashes, smoke)
			continue
		if weapon == GRENADE:
			if age < FUSE:
				var part := minf(age / THROWN_FOR, 1.0)
				var high := 4.0 * THROWN_UP * from.distance_to(to) * part * (1.0 - part)
				grenades.append(_sized(from.lerp(to, part) + Vector3.UP * high, maxf(wide, GRENADE_SIZE)))
			_burst(to, age - FUSE, 1.2, flashes, smoke)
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
			if since < FLASH_LASTS * (2.0 if is_cannon else 1.0):
				flashes.append(_sized(from + (end - from).normalized() * (3.0 if is_cannon else 0.8), size))
			if since < FLIES_FOR:
				tracers.append(_tracer(from, end, since / FLIES_FOR, maxf(wide, 0.2 if is_cannon else 0.05)))
		if is_cannon:
			_burst(to, age - FLIES_FOR, 1.8, flashes, smoke)
	_place(_tracers.multimesh, tracers)
	_place(_flashes.multimesh, flashes)
	_place(_smoke.multimesh, smoke)
	_place(_grenades.multimesh, grenades)


func _burst(at: Vector3, since: float, size: float, flashes: Array[Transform3D], smoke: Array[Transform3D]) -> void:
	if since < 0.0:
		return
	if since < BURSTS_FOR:
		flashes.append(_sized(at, size))
	else:
		smoke.append(_sized(at + Vector3.UP * since * 2.0, size * (0.8 + since)))


func _tracer(from: Vector3, to: Vector3, part: float, wide: float) -> Transform3D:
	var tail := from.lerp(to, maxf(0.0, part - TRACER))
	var head := from.lerp(to, part + 0.02)
	var along := head - tail
	# Someone right below the muzzle is shot straight down.
	var up := Vector3.RIGHT if along.cross(Vector3.UP).is_zero_approx() else Vector3.UP
	return Transform3D(Basis.looking_at(along, up).scaled_local(Vector3(wide, wide, along.length())), (tail + head) / 2.0)


func _sized(at: Vector3, size: float) -> Transform3D:
	return Transform3D(Basis.from_scale(Vector3.ONE * size), at)


func _ball(color: Color, shading: BaseMaterial3D.ShadingMode) -> SphereMesh:
	var ball := SphereMesh.new()
	ball.radius = 1.0
	ball.height = 2.0
	ball.radial_segments = 7
	ball.rings = 4
	ball.material = _of(color, shading)
	return ball


func _of(color: Color, shading: BaseMaterial3D.ShadingMode) -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	material.shading_mode = shading
	material.albedo_color = color
	return material


func _place(copies: MultiMesh, transforms: Array[Transform3D]) -> void:
	copies.instance_count = transforms.size()
	for index in transforms.size():
		copies.set_instance_transform(index, transforms[index])
