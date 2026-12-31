class_name HouseFires
extends Node3D
## Houses that burn: flames in the windows and over the roof, and the smoke above them.

const FLAME := Color(1.0, 0.55, 0.18, 0.85)
const SMOKE := Color(0.16, 0.15, 0.15)
const FLAMES := 6
const SMOKE_PUFFS := 9
## Only houses this close are drawn as they burn, in metres.
const SEEN_WITHIN := 600.0
const HIGH := 3.2
## Smoke rises this high in so many seconds, and the wind takes it along.
const RISES := 34.0
const RISES_FOR := 11.0
const DRIFTS := Vector3(16.0, 0.0, 9.0)

var _puffs := Puffs.new()


func _init() -> void:
	add_child(_puffs)


func light_up(light: Color, haze: Vector2) -> void:
	_puffs.light_up(light, haze)


## All houses that burn now, by where they stand, at this second of the war.
func show_fires(houses: PackedVector3Array, around: Vector2, seconds: float) -> void:
	_puffs.clear()
	for house in houses:
		if Vector2(house.x, house.z).distance_to(around) > SEEN_WITHIN:
			continue
		var who := fposmod(house.x * 0.37 + house.z * 0.73, 1.0)
		for puff in SMOKE_PUFFS:
			var own := fposmod(who + puff * 0.381, 1.0)
			var part := fposmod(seconds / RISES_FOR + puff / float(SMOKE_PUFFS) + who, 1.0)
			var color := SMOKE
			color.a = 0.6 * minf(part * 8.0, 1.0) * (1.0 - part)
			_puffs.add(house + Vector3.UP * (HIGH + RISES * part) + DRIFTS * part * part, Vector2.ONE * (2.0 + 7.0 * part) * (0.8 + 0.4 * own), color, own)
		for flame in FLAMES:
			var own := fposmod(who + flame * 0.618, 1.0)
			var flickers := 0.7 + 0.3 * sin(seconds * (7.0 + 5.0 * own) + own * TAU)
			var aside := Vector3(lerpf(-2.8, 2.8, own), 0.0, 1.8 if flame % 2 else -1.8)
			_puffs.add(house + aside + Vector3.UP * (1.2 + 2.2 * own * flickers), Vector2(1.0, 1.7) * flickers, FLAME, own, 1.0)
	_puffs.show_them()


## How many puffs are drawn now.
func count() -> int:
	return _puffs.count()
