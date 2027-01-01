class_name SquadCard
extends Button
## One squad at a glance: how many men it has, how they feel and what they are doing. A click chooses it.

const RESERVE := 4

var number: int
var _men := Ui.label("", &"TitleLabel")
var _mood := Ui.label("", &"SmallLabel")
var _does := Ui.label("", &"SmallLabel")


func _init(squad: int, choose_it: Callable) -> void:
	number = squad
	theme_type_variation = &"CardButton"
	toggle_mode = true
	focus_mode = Control.FOCUS_NONE
	tooltip_text = "Key %d" % (squad + 1)
	pressed.connect(choose_it)
	var stack := VBoxContainer.new()
	stack.add_theme_constant_override("separation", 0)
	stack.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(stack)
	stack.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 8)
	var top := HBoxContainer.new()
	top.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var its_name := Ui.label(name_of(squad), &"QuietLabel")
	its_name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	top.add_child(its_name)
	top.add_child(_men)
	stack.add_child(top)
	for line: Label in [_mood, _does]:
		line.clip_text = true
		stack.add_child(line)


static func name_of(squad: int) -> String:
	return "Reserve" if squad == RESERVE else "Squad %d" % (squad + 1)


func show_war(war: WarSession, is_chosen: bool) -> void:
	var strengths := war.squad_strengths()
	visible = number < strengths.size()
	if not visible:
		return
	set_pressed_no_signal(is_chosen)
	disabled = strengths[number] == 0
	_men.text = str(strengths[number])
	_mood.text = war.squad_moods()[number]
	_does.text = _what_it_does(war)


## The most urgent thing comes first, because there is room for only one.
func _what_it_does(war: WarSession) -> String:
	if war.men_running(number):
		return "%d ran" % war.men_running(number)
	if war.hesitates(number):
		return "Hesitating"
	if war.is_down(number):
		return "Keeping down"
	return "Holding fire" if war.is_holding_fire(number) else ""
