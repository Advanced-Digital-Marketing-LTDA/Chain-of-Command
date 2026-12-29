class_name ShellBursts
extends Node3D
## What a shell throws up where it lands: a flash, earth and snow that fall back, and smoke that drifts off.

const FLASH := Color(1.0, 0.72, 0.32)
const EARTH := Color(0.16, 0.13, 0.11)
const SNOW := Color(0.86, 0.88, 0.93)
const SMOKE := Color(0.3, 0.3, 0.32)
## In seconds after it has landed.
const FLASH_LASTS := 0.16
const EARTH_LASTS := 1.8
const SMOKE_LASTS := 6.0
const HIGHEST := 10.0
const SPOUTS := 7
const STEPS := 4
const SMOKE_PUFFS := 6
const LIGHTS := 3

var _puffs := Puffs.new()
var _lights: Array[OmniLight3D] = []


func _init() -> void:
	add_child(_puffs)
	for _index in LIGHTS:
		var light := OmniLight3D.new()
		light.light_color = FLASH
		light.omni_range = 45.0
		light.hide()
		_lights.append(light)
		add_child(light)


func light_up(light: Color, haze: Vector2) -> void:
	_puffs.light_up(light, haze)


## Each burst is where it is, with the seconds since it landed as w.
func show_bursts(bursts: PackedVector4Array) -> void:
	_puffs.clear()
	var lit := 0
	for burst in bursts:
		var at := Vector3(burst.x, burst.y, burst.z)
		var who := fposmod(burst.x * 0.37 + burst.z * 0.73, 1.0)
		if burst.w < SMOKE_LASTS:
			_add_smoke(at, burst.w, who)
		if burst.w < EARTH_LASTS:
			_add_earth(at, burst.w, who)
		if burst.w < FLASH_LASTS:
			_puffs.add(at + Vector3.UP * 1.2, Vector2.ONE * 3.4, FLASH, who, 1.0)
			if lit < LIGHTS:
				_lights[lit].position = at + Vector3.UP * 3.0
				_lights[lit].light_energy = 9.0 * (1.0 - burst.w / FLASH_LASTS)
				lit += 1
	for index in LIGHTS:
		_lights[index].visible = index < lit
	_puffs.show_them()


## Spouts that fly apart. They are thrown up fast, and fall back like anything else.
func _add_earth(at: Vector3, since: float, who: float) -> void:
	var part := since / EARTH_LASTS
	for spout in SPOUTS:
		var own := fposmod(who + spout * 0.618, 1.0)
		var aside := Vector3.RIGHT.rotated(Vector3.UP, spout * TAU / SPOUTS + who * TAU) * (1.2 + 4.5 * own) * part
		var high := HIGHEST * (0.45 + 0.55 * own) * 4.0 * part * (1.0 - part)
		var color := SNOW if spout % 3 == 0 else EARTH
		for step in STEPS:
			var along := (step + 1.0) / STEPS
			var size := (0.5 + 1.1 * along) * (0.8 + part)
			color.a = (1.0 - part * part) * 0.95
			_puffs.add(at + aside * along + Vector3.UP * (high * along + 0.3), Vector2(size * 0.7, size), color, own + step * 0.21)


func _add_smoke(at: Vector3, since: float, who: float) -> void:
	var part := since / SMOKE_LASTS
	for puff in SMOKE_PUFFS:
		var own := fposmod(who + puff * 0.381, 1.0)
		var aside := Vector3.RIGHT.rotated(Vector3.UP, own * TAU) * (0.6 + 2.2 * part)
		var drift := Vector3(part * 7.0, 1.0 + puff * 0.9 * minf(since * 1.5, 1.0) + part * (4.0 + 3.0 * own), part * 4.0)
		var color := SMOKE.lerp(SNOW, 0.35 * part)
		color.a = 0.62 * (1.0 - part) * minf(since * 6.0, 1.0)
		_puffs.add(at + aside + drift, Vector2.ONE * (1.5 + 3.4 * part) * (0.8 + 0.4 * own), color, own)
