class_name ShellBursts
extends Node3D
## What a shell throws up where it lands: a flash, a column of earth and smoke that drifts off.

const FLASH := Color(1.0, 0.82, 0.45)
const EARTH := Color(0.24, 0.19, 0.16)
const SMOKE := Color(0.42, 0.42, 0.45)
## In seconds after it has landed.
const FLASH_LASTS := 0.18
const EARTH_LASTS := 1.4
const SMOKE_LASTS := 6.0
const HIGHEST := 9.0
const PUFFS := 3

var _flashes := MultiMeshInstance3D.new()
var _columns := MultiMeshInstance3D.new()
var _smoke := MultiMeshInstance3D.new()


func _init() -> void:
	var flash := SphereMesh.new()
	flash.radius = 1.0
	flash.height = 2.0
	flash.radial_segments = 8
	flash.rings = 4
	var glows := StandardMaterial3D.new()
	glows.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	glows.albedo_color = FLASH
	flash.material = glows
	var column := LowPoly.begin()
	# Narrow at the bottom and wide at the top.
	LowPoly.add_cone(column, 8, 1.0, 0.0, 0.32, EARTH)
	LowPoly.add_cone(column, 8, 1.0, 1.15, 0.32, EARTH)
	var puff := SphereMesh.new()
	puff.radius = 1.0
	puff.height = 1.6
	puff.radial_segments = 7
	puff.rings = 4
	var hangs := StandardMaterial3D.new()
	hangs.albedo_color = SMOKE
	hangs.roughness = 1.0
	puff.material = hangs
	var meshes: Array[Mesh] = [flash, LowPoly.finish(column), puff]
	var all: Array[MultiMeshInstance3D] = [_flashes, _columns, _smoke]
	for index in all.size():
		all[index].multimesh = MultiMesh.new()
		all[index].multimesh.transform_format = MultiMesh.TRANSFORM_3D
		all[index].multimesh.mesh = meshes[index]
		add_child(all[index])


## Each burst is where it is, with the seconds since it landed as w.
func show_bursts(bursts: PackedVector4Array) -> void:
	var flashes: Array[Transform3D] = []
	var columns: Array[Transform3D] = []
	var smoke: Array[Transform3D] = []
	for burst in bursts:
		var at := Vector3(burst.x, burst.y, burst.z)
		if burst.w < FLASH_LASTS:
			flashes.append(_sized(at + Vector3.UP, Vector3.ONE * 3.2))
		if burst.w < EARTH_LASTS:
			# Thrown up fast, it falls back like anything else.
			var part := burst.w / EARTH_LASTS
			var high := HIGHEST * 4.0 * (part + 0.08) * (1.08 - part)
			columns.append(_sized(at, Vector3(4.0 + 7.0 * part, high, 4.0 + 7.0 * part)))
		if burst.w < SMOKE_LASTS:
			var part := burst.w / SMOKE_LASTS
			for puff in PUFFS:
				var aside := Vector3.RIGHT.rotated(Vector3.UP, puff * TAU / PUFFS + burst.x) * (0.8 + part)
				var drift := Vector3(part * 5.0, 1.2 + puff * 1.3 + part * 5.0, part * 3.0)
				smoke.append(_sized(at + aside + drift, Vector3.ONE * (1.0 + 1.6 * part) * minf(1.0, (1.0 - part) * 2.0)))
	_place(_flashes.multimesh, flashes)
	_place(_columns.multimesh, columns)
	_place(_smoke.multimesh, smoke)


func _sized(at: Vector3, size: Vector3) -> Transform3D:
	return Transform3D(Basis.from_scale(size), at)


func _place(copies: MultiMesh, transforms: Array[Transform3D]) -> void:
	copies.instance_count = transforms.size()
	for index in transforms.size():
		copies.set_instance_transform(index, transforms[index])
