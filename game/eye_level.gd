class_name EyeLevel
extends CanvasLayer
## What the player has in first person: a compass, the rounds in their rifle and where it points. Enemies
## are never marked.

const INK := Color(0.12, 0.15, 0.2)
const PAPER := Color(0.97, 0.97, 0.94)
const POINTS: Array[String] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"]
const COMPASS := Vector2(420.0, 34.0)
## How many degrees the compass shows from end to end, and between its marks.
const COMPASS_SHOWS := 120.0
const MARKS_APART := 15
## Below the messages.
const BELOW_THE_BAR := 130.0
const SMALL := 15
const NOTES_WIDTH := 640.0
const ABOVE_THE_SQUADS := 8.0
## How long each line of the crosshair is, in pixels.
const LINE := 9.0
const BINOCULARS := "
shader_type canvas_item;
uniform vec2 size;
void fragment() {
	vec2 at = (UV - 0.5) * size / size.y;
	at.x = abs(at.x) - 0.2;
	float edge = length(at);
	COLOR = vec4(0.0, 0.0, 0.0, smoothstep(0.46, 0.475, edge));
}
"

var _view := Control.new()
var _binoculars := ColorRect.new()
## Stands on top of what the leader's screen shows in the same corner.
var _carried: PanelContainer
var _rifle: Label
var _notes: Label
var _paused: Label
var _heading := 0.0
## How far shots may go astray, in pixels, or nothing over the sights.
var _astray := -1.0


func _ready() -> void:
	var mask := ShaderMaterial.new()
	mask.shader = Shader.new()
	mask.shader.code = BINOCULARS
	_binoculars.material = mask
	for shown: Control in [_binoculars, _view]:
		shown.mouse_filter = Control.MOUSE_FILTER_IGNORE
		add_child(shown)
		shown.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_view.draw.connect(_draw_view)
	var stack := Ui.panel(self, Control.PRESET_BOTTOM_LEFT)
	_carried = stack.get_parent()
	_rifle = Ui.label("", &"TitleLabel")
	stack.add_child(_rifle)
	_notes = Ui.paragraph("", NOTES_WIDTH)
	stack.add_child(_notes)
	_paused = Ui.label("Paused. Space goes on, and H lists the keys.")
	stack.add_child(_paused)


## The corner on the left is taken from this height down.
func show_war(war: WarSession, eyes: FirstPerson, taken_from: float) -> void:
	_carried.offset_bottom = taken_from - ABOVE_THE_SQUADS - _view.size.y
	_heading = eyes.rotation.y
	var high := _view.size.y
	var pixels := high / 2.0 / tan(deg_to_rad(eyes.fov) / 2.0)
	var has_a_crosshair := not eyes.over_the_sights and not eyes.through_binoculars and not war.player_has_fallen()
	_astray = tan(war.goes_astray(false)) * pixels if has_a_crosshair else -1.0
	_binoculars.visible = eyes.through_binoculars
	(_binoculars.material as ShaderMaterial).set_shader_parameter("size", _view.size)
	_paused.visible = war.is_paused()
	_rifle.text = _rounds(war)
	var notes: PackedStringArray = [] if war.player_has_fallen() else [_wounds(war), _found(war)]
	notes = PackedStringArray(Array(notes).filter(func(note: String) -> bool: return not note.is_empty()))
	_notes.text = "\n".join(notes)
	_notes.visible = not notes.is_empty()
	_view.queue_redraw()


func _rounds(war: WarSession) -> String:
	if war.player_has_fallen():
		return "You have fallen"
	var rounds := war.rounds()
	var carries := "%s, %d of %d rounds, %d more" % [WarText.ARMS[war.arm()], rounds, war.magazine(), war.spare_rounds()]
	if war.is_loading():
		carries = "Loading"
	elif rounds == 0:
		carries = "%s, no rounds left" % WarText.ARMS[war.arm()]
	if war.grenades():
		carries += ", " + WarText.grenades(war.grenades())
	return carries + "\nSights set to %d m" % war.sight()


func _wounds(war: WarSession) -> String:
	var wounds := war.wounds()
	if wounds.bandaging >= 0.0:
		return "Bandaging, %d seconds. Stand still." % ceili(wounds.bandaging)
	var parts: PackedStringArray = []
	if wounds.leg:
		parts.append("Your leg bleeds, and you limp.")
	if wounds.arm:
		parts.append("Your arm bleeds, and your aim shakes.")
	if parts:
		parts.append("Z bandages you.")
	return " ".join(parts)


func _found(war: WarSession) -> String:
	var found := war.found()
	if found.is_empty():
		return ""
	var where := "The bunker's cache" if found.cache else "The dead man here"
	var text := "%s has %s. Y takes it" % [where, WarText.ARMS[found.arm]]
	return text + (" with everything else, U takes only the rounds, grenades and charges." if found.more else ".")


func _draw_view() -> void:
	draw_compass(_view, _heading)
	if _astray < 0.0:
		return
	var middle := _view.size / 2.0
	for line: Array in [[INK, 4.0], [PAPER, 2.0]]:
		for way: Vector2 in [Vector2.UP, Vector2.DOWN, Vector2.LEFT, Vector2.RIGHT]:
			_view.draw_line(middle + way * _astray, middle + way * (_astray + LINE), line[0], line[1])


## For someone who looks this way, as a turn to the left from -z.
static func draw_compass(on: Control, heading: float) -> void:
	var box := Rect2(Vector2((on.size.x - COMPASS.x) / 2.0, BELOW_THE_BAR), COMPASS)
	on.draw_rect(box, Color(INK, 0.75))
	# South is towards -z, and turning left goes against the clock.
	var bearing := 180.0 - rad_to_deg(heading)
	var font := on.get_theme_default_font()
	for degrees in range(0, 360, MARKS_APART):
		var off := wrapf(degrees - bearing, -180.0, 180.0)
		if absf(off) > COMPASS_SHOWS / 2.0 - 4.0:
			continue
		var x := box.get_center().x + off / COMPASS_SHOWS * COMPASS.x
		if degrees % 45 == 0:
			on.draw_string(font, Vector2(x - 20.0, box.position.y + 23.0), POINTS[degrees / 45], HORIZONTAL_ALIGNMENT_CENTER, 40.0, SMALL, PAPER)
		else:
			on.draw_line(Vector2(x, box.position.y + 12.0), Vector2(x, box.position.y + 22.0), PAPER, 1.5)
	var tip := Vector2(box.get_center().x, box.end.y)
	on.draw_colored_polygon(PackedVector2Array([tip, tip + Vector2(-6.0, 8.0), tip + Vector2(6.0, 8.0)]), PAPER)
