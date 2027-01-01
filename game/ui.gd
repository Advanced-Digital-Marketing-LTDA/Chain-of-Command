class_name Ui
## Small helpers for building screens in code. Every Post has the same screen: who the player is and what they
## were ordered at the top left, the map or the battlefield in the middle, and what they can do around it.
## Gold always means whoever the next Order goes to.

## How high the bar at the top of every screen is.
const BAR := 48.0
const BACKGROUND := Color(0.086, 0.094, 0.102)
const SCRIM := Color(0.04, 0.045, 0.05, 0.72)
const GAP := 12
const TAG_FROM_THE_EDGE := 10.0
## The keys of a list, in the order in which they lie side by side.
const KEYS_IN_A_ROW: Array[Key] = [KEY_1, KEY_2, KEY_3, KEY_4, KEY_5, KEY_6, KEY_7, KEY_8, KEY_9, KEY_0]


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


static func button(text: String, action: Callable, variation := &"") -> Button:
	var made := Button.new()
	made.text = text
	made.focus_mode = Control.FOCUS_NONE
	made.theme_type_variation = variation
	made.pressed.connect(action)
	return made


## What is written on the key for a place in a list. After the tenth there is none.
static func key_in_a_row(number: int) -> String:
	return char(KEYS_IN_A_ROW[number]) if number < KEYS_IN_A_ROW.size() else ""


## A button with a small tag at its right end: the key that does the same, or the military sign of a level.
static func tagged(text: String, tag: String, action: Callable, variation := &"TaggedButton") -> Button:
	var made := button(text, action, variation)
	made.alignment = HORIZONTAL_ALIGNMENT_LEFT
	var its_tag := label(tag, &"TagLabel")
	its_tag.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	its_tag.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	its_tag.mouse_filter = Control.MOUSE_FILTER_IGNORE
	made.add_child(its_tag)
	its_tag.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	its_tag.offset_right = -TAG_FROM_THE_EDGE
	# The tag goes dark or dim with the name beside it.
	made.draw.connect(func() -> void:
		if made.disabled:
			its_tag.self_modulate = made.get_theme_color("font_disabled_color")
		else:
			its_tag.self_modulate = made.get_theme_color("font_pressed_color") if made.button_pressed else Color.WHITE)
	made.ready.connect(func() -> void:
		if variation == &"SignButton":
			return
		var right := made.get_theme_stylebox("normal").content_margin_right
		var wider := its_tag.get_minimum_size().x + 2.0 * TAG_FROM_THE_EDGE - right
		if wider > 0.0:
			made.custom_minimum_size.x = made.get_minimum_size().x + wider)
	return made


## A button with the military sign of a level above its name.
static func with_a_sign(text: String, sign_of_it: String, action: Callable) -> Button:
	var made := tagged(text, sign_of_it, action, &"SignButton")
	made.alignment = HORIZONTAL_ALIGNMENT_CENTER
	var its_sign: Label = made.get_child(0)
	its_sign.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	its_sign.vertical_alignment = VERTICAL_ALIGNMENT_TOP
	its_sign.offset_right = 0.0
	its_sign.offset_top = 3.0
	return made


## Makes buttons or other controls share the width of their row.
static func share(row: Container) -> void:
	for child: Control in row.get_children():
		child.size_flags_horizontal = Control.SIZE_EXPAND_FILL


## A heading for each part of the border, and below it a button for each of its divisions. `made` makes the
## button of a division from its number.
static func by_front(stack: VBoxContainer, divisions: Array[Dictionary], made: Callable) -> void:
	var grids: Dictionary[String, GridContainer] = {}
	for number in divisions.size():
		var front: String = divisions[number].front
		if front not in grids:
			stack.add_child(label(front, &"SmallLabel"))
			grids[front] = GridContainer.new()
			grids[front].columns = 3
			stack.add_child(grids[front])
		grids[front].add_child(made.call(number))
	for front in grids:
		share(grids[front])


## A heading with a hairline above it, for one group of things in a stack.
static func section(stack: VBoxContainer, title: String) -> VBoxContainer:
	var made := VBoxContainer.new()
	made.add_child(HSeparator.new())
	made.add_child(label(title, &"SmallLabel"))
	stack.add_child(made)
	return made


static func clear(box: Container) -> void:
	for old in box.get_children():
		box.remove_child(old)
		old.queue_free()


static func background(parent: Node) -> void:
	_fill(parent, BACKGROUND)


## Darkens everything behind something that waits for an answer, and keeps clicks off it.
static func scrim(parent: Node) -> ColorRect:
	return _fill(parent, SCRIM)


static func _fill(parent: Node, color: Color) -> ColorRect:
	var made := ColorRect.new()
	made.color = color
	parent.add_child(made)
	made.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	return made


## A panel with its contents stacked from top to bottom. Returns the stack.
static func panel(parent: Node, preset: Control.LayoutPreset, variation := &"") -> VBoxContainer:
	var stack := stack_in(parent, variation)
	var made: PanelContainer = stack.get_parent()
	made.set_anchors_and_offsets_preset(preset, Control.PRESET_MODE_MINSIZE, GAP)
	made.grow_horizontal = _growth(made.anchor_left)
	made.grow_vertical = _growth(made.anchor_top)
	return stack


## The same inside a container, which gives it its place.
static func stack_in(parent: Node, variation := &"") -> VBoxContainer:
	var made := PanelContainer.new()
	made.theme_type_variation = variation
	var stack := VBoxContainer.new()
	made.add_child(stack)
	parent.add_child(made)
	return stack


static func _growth(anchor: float) -> Control.GrowDirection:
	if anchor == 0.5:
		return Control.GROW_DIRECTION_BOTH
	return Control.GROW_DIRECTION_END if anchor == 0.0 else Control.GROW_DIRECTION_BEGIN
