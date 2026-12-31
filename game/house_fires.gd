class_name HouseFires
extends Node3D
## Houses that burn: flames in the windows and over the roof, and the smoke above them.

const FLAME := Color(1.0, 0.55, 0.18, 0.85)
const SMOKE := Color(0.16, 0.15, 0.15)
## Flames come out of the windows on both long sides, and out of the roof.
const AT_THE_WALLS := 6
const ON_THE_ROOF := 5
const WALL := 3.0
const RIDGE := 5.0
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
		for flame in AT_THE_WALLS + ON_THE_ROOF:
			var own := fposmod(who + flame * 0.618, 1.0)
			var flickers := 0.7 + 0.3 * sin(seconds * (7.0 + 5.0 * own) + own * TAU)
			var along := lerpf(-3.0, 3.0, own)
			if flame < AT_THE_WALLS:
				var from_the_window := Vector3(along, 1.4 + flickers, WALL if flame % 2 else -WALL)
				_puffs.add(house + from_the_window, Vector2(1.2, 2.2) * flickers, FLAME, own, 1.0)
			else:
				_puffs.add(house + Vector3(along, RIDGE + flickers, 0.0), Vector2(2.4, 3.4) * flickers, FLAME, own, 1.0)
	_puffs.show_them()


## How many puffs are drawn now.
func count() -> int:
	return _puffs.count()
