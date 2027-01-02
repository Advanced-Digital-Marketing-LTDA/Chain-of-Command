class_name Hands
extends Node3D
## The player's own hands and sleeves, around the weapon that they are a child of. In metres.

## Where the wrist of each hand is, as in art/held.py.
const WRISTS: Dictionary[String, Vector3] = {
	"left": Vector3(-0.03, -0.046, 0.085), "right": Vector3(0.046, -0.042, 0.095), "works": Vector3(0.05, -0.045, 0.12)
}
const LEFT_ELBOW := Vector3(-0.17, -0.36, 0.28)
const RIGHT_ELBOW := Vector3(0.2, -0.34, 0.56)
## What the right hand holds to shoot, and where the left one takes a magazine.
const GRIP := Vector3(0.0, -0.08, 0.19)
const MAGAZINE := Vector3(0.0, -0.15, 0.02)
## In °C: nobody wears mittens when it is warmer.
const COLD := 5.0
## In seconds: how long a hand takes from one place to another.
const REACHES_IN := 0.16

var _hands: Dictionary[String, MeshInstance3D] = {}
var _sleeves: Array[MeshInstance3D] = []
var _bare: Dictionary[String, Mesh] = {}
var _mittens: Dictionary[String, Mesh] = {}
## How far the right hand has let go of the grip, and the left one of the stock, from 0 to 1.
var _works := 0.0
var _loads := 0.0


func _init() -> void:
	for which: String in WRISTS:
		_bare[which] = Models.held("hand_%s_bare" % which)
		_mittens[which] = Models.held("hand_%s_mitten" % which)
		_hands[which] = _shown(_mittens[which])
	var sleeve := Models.held("sleeve")
	_sleeves = [_shown(sleeve), _shown(sleeve)]


func dress(temperature: float) -> void:
	var worn := _mittens if temperature < COLD else _bare
	for which in _hands:
		_hands[which].mesh = worn[which]


## The left hand holds the weapon here. The right one works at `place`, or holds the grip without one, and the
## left one brings a magazine if it `brings_one`.
func hold(delta: float, left: Vector3, place: Variant, brings_one: bool) -> void:
	_works = move_toward(_works, 0.0 if place == null else 1.0, delta / REACHES_IN)
	_loads = move_toward(_loads, 1.0 if brings_one else 0.0, delta / REACHES_IN)
	_hands.left.position = left.lerp(MAGAZINE, smoothstep(0.0, 1.0, _loads))
	_hands.right.position = GRIP
	if place != null:
		_hands.works.position = GRIP.lerp(place, smoothstep(0.0, 1.0, _works))
	else:
		_hands.works.position = _hands.works.position.lerp(GRIP, 1.0 - _works)
	_hands.works.visible = _works > 0.5
	_hands.right.visible = not _hands.works.visible
	_reach(_sleeves[0], "left", LEFT_ELBOW)
	_reach(_sleeves[1], "works" if _hands.works.visible else "right", RIGHT_ELBOW)


func _reach(sleeve: MeshInstance3D, which: String, elbow: Vector3) -> void:
	var wrist := _hands[which].position + WRISTS[which]
	sleeve.transform = Transform3D(Basis.looking_at(wrist - elbow), wrist)


func _shown(mesh: Mesh) -> MeshInstance3D:
	var shown := MeshInstance3D.new()
	shown.mesh = mesh
	shown.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(shown)
	return shown
