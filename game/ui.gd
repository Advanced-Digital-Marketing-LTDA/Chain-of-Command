class_name Ui
## Small helpers for building screens in code.


static func label(text: String, variation := &"") -> Label:
	var made := Label.new()
	made.text = text
	made.theme_type_variation = variation
	return made


## A label that wraps within this width.
static func paragraph(text: String, width: float, variation := &"") -> Label:
	var made := label(text, variation)
	made.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	made.custom_minimum_size.x = width
	return made


static func button(text: String, action: Callable) -> Button:
	var made := Button.new()
	made.text = text
	made.focus_mode = Control.FOCUS_NONE
	made.pressed.connect(action)
	return made


static func background(parent: Node) -> void:
	var made := ColorRect.new()
	made.color = Color(0.12, 0.155, 0.215)
	parent.add_child(made)
	made.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)


## A panel with its contents stacked from top to bottom. Returns the stack.
static func panel(parent: Node, preset: Control.LayoutPreset) -> VBoxContainer:
	var made := PanelContainer.new()
	var stack := VBoxContainer.new()
	made.add_child(stack)
	parent.add_child(made)
	made.set_anchors_and_offsets_preset(preset, Control.PRESET_MODE_MINSIZE, 16)
	made.grow_horizontal = _growth(made.anchor_left)
	made.grow_vertical = _growth(made.anchor_top)
	return stack


static func _growth(anchor: float) -> Control.GrowDirection:
	if anchor == 0.5:
		return Control.GROW_DIRECTION_BOTH
	return Control.GROW_DIRECTION_END if anchor == 0.0 else Control.GROW_DIRECTION_BEGIN
