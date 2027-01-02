class_name EyeLevel
extends CanvasLayer
## What the player has in first person: the rounds in their rifle, and a compass when they ask for it. Nothing
## shows where it points but its own barrel, and enemies are never marked. Only a kill shows for a moment.

const INK := Color(0.12, 0.15, 0.2)
const PAPER := Color(0.97, 0.97, 0.94)
const POINTS: Array[String] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"]
const COMPASS := Vector2(420.0, 34.0)
## How many degrees the compass shows from end to end, and between its marks.
const COMPASS_SHOWS := 120.0
const MARKS_APART := 15
## Messages come below it.
const BELOW_THE_BAR := 60.0
const SMALL := 15
const NOTES_WIDTH := 380.0
## For how many seconds a kill is marked, and from where to where its four strokes go from the middle, in pixels.
const KILL_SHOWS := 0.5
const KILL_FROM := 5.0
const KILL_TO := 10.0
## For how many seconds the player reads what they carry after it has changed.
const CARRIES_SHOW := 4.0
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
## In the corner opposite to what the player was ordered.
var _carried: PanelContainer
var _rifle: Label
var _carries: Label
var _notes: Label
var _paused: Label
var _heading := 0.0
## How many the player has killed, and what is left of the mark for the last one, from 1 to 0.
var _kills := 0
var _marked := 0.0
var _shows_the_compass := false
var _carries_show := 0.0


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
	var stack := Ui.panel(self, Control.PRESET_BOTTOM_LEFT, &"GlassPanel")
	_carried = stack.get_parent()
	_rifle = Ui.label("", &"BigLabel")
	stack.add_child(_rifle)
	_carries = Ui.label("")
	stack.add_child(_carries)
	_notes = Ui.paragraph("", NOTES_WIDTH)
	stack.add_child(_notes)
	_paused = Ui.label("Paused. Enter goes on, H lists the keys, I shows your squad.", &"SmallLabel")
	stack.add_child(_paused)


## What has happened before doesn't show.
func begin(war: WarSession) -> void:
	_kills = war.kills()
	_marked = 0.0


func show_war(war: WarSession, eyes: FirstPerson, delta: float, looks_up: bool) -> void:
	_marked = move_toward(_marked, 0.0, delta / KILL_SHOWS)
	if war.kills() > _kills:
		_marked = 1.0
	_kills = war.kills()
	_heading = eyes.rotation.y
	_binoculars.visible = eyes.through_binoculars
	(_binoculars.material as ShaderMaterial).set_shader_parameter("size", _view.size)
	_paused.visible = war.is_paused()
	_rifle.text = _rounds(war)
	var carries := _weapon(war)
	_carries_show = CARRIES_SHOW if carries != _carries.text else _carries_show - delta
	_carries.text = carries
	_carries.visible = not war.player_has_fallen() and (looks_up or _carries_show > 0.0)
	_shows_the_compass = looks_up
	var notes: PackedStringArray = [] if war.player_has_fallen() else [_wounds(war), _rest(war, eyes), _found(war)]
	notes = PackedStringArray(Array(notes).filter(func(note: String) -> bool: return not note.is_empty()))
	_notes.text = "\n".join(notes)
	_notes.visible = not notes.is_empty()
	_view.queue_redraw()


func _rounds(war: WarSession) -> String:
	if war.player_has_fallen():
		return "You have fallen"
	if war.is_loading():
		return "Loading"
	var rounds := war.rounds()
	return "%d of %d, %d more" % [rounds, war.magazine(), war.spare_rounds()] if rounds else "No rounds left"


func _weapon(war: WarSession) -> String:
	var weapon := "You carry %s, sights at %d m" % [WarText.ARMS[war.arm()], war.sight()]
	return weapon + ("\n" + WarText.grenades(war.grenades()) if war.grenades() else "")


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
		parts.append("7 bandages you.")
	return " ".join(parts)


func _rest(war: WarSession, eyes: FirstPerson) -> String:
	if eyes.rests:
		return "Your weapon is rested."
	return "V rests your weapon here." if eyes.over_the_sights and war.can_rest() else ""


func _found(war: WarSession) -> String:
	var found := war.found()
	if found.is_empty():
		return ""
	var where := "The bunker's cache" if found.cache else "The dead man here"
	var text := "%s has %s. Y takes it" % [where, WarText.ARMS[found.arm]]
	return text + (" with everything else, U takes only the rounds, grenades and charges." if found.more else ".")


func _draw_view() -> void:
	if _shows_the_compass:
		draw_compass(_view, _heading)
	if _marked == 0.0:
		return
	for corner: Vector2 in [Vector2(-1.0, -1.0), Vector2(1.0, -1.0), Vector2(1.0, 1.0), Vector2(-1.0, 1.0)]:
		var middle := _view.size / 2.0
		_view.draw_line(middle + corner * KILL_FROM, middle + corner * KILL_TO, Color(PAPER, _marked), 1.5, true)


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
