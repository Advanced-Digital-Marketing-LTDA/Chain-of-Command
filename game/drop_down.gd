class_name DropDown
extends Control
## A list that opens below a button, and closes again with a click next to it or on one of its buttons.

var stack: VBoxContainer
var _opener: Button
var _panel: PanelContainer


## The opener belongs to whoever builds the screen. This goes on top of everything else there.
func _init(opener: Button) -> void:
	_opener = opener
	hide()
	set_anchors_preset(Control.PRESET_FULL_RECT)
	stack = Ui.stack_in(self, &"MenuPanel")
	_panel = stack.get_parent()
	stack.add_theme_constant_override("separation", 2)
	opener.pressed.connect(func() -> void: visible = not visible)
	visibility_changed.connect(_go_below_the_opener)
	_panel.resized.connect(_go_below_the_opener)


## Adds a button that closes the list and does this.
func offer(made: Button) -> void:
	stack.add_child(closes_it(made))


## The same for a button that goes somewhere else in the list.
func closes_it(made: Button) -> Button:
	made.alignment = HORIZONTAL_ALIGNMENT_LEFT
	made.pressed.connect(hide)
	return made


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.is_pressed():
		hide()


func _go_below_the_opener() -> void:
	if not is_visible_in_tree():
		return
	_panel.reset_size()
	var below := _opener.get_global_rect()
	_panel.position.x = minf(below.position.x, size.x - _panel.size.x - Ui.GAP)
	_panel.position.y = below.end.y + 4.0
