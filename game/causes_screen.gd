class_name CausesScreen
extends CanvasLayer
## Everything that has happened in the War. Whatever the player chooses can be followed back to what caused
## it and forward to what came of it, through every level of command. It shows the truth, not Reports.

const LEVELS: Dictionary[String, String] = {
	"": "Everyone",
	"general": "General",
	"superiors": "Regiments and battalions",
	"companies": "Companies",
	"platoons": "Platoons",
	"squads": "Squads",
	"soviets": "Soviets",
}
const MATTERS: Dictionary[String, String] = {
	"": "Everything",
	"commands": "Orders and decisions",
	"messages": "Messages",
	"fights": "Fights",
	"fates": "Men and Morale",
	"supply": "Supply",
}
## How the links between the levels have done, and what that says about them.
const STATUSES: Dictionary[String, String] = {
	"without effect": "Without effect: this happened, but nothing came of it",
	"never happened": "Never happened so far",
	"working": "Working",
}
const ON_A_PAGE := 60
## How many steps back and forward are shown at once, and how many events next to each other.
const STEPS_SHOWN := 3
const SHOWN_AT_ONCE := 8
const INDENT := 28
const LIST_WIDTH := 0.42

var _war: WarSession
var _was_paused := false
var _level := ""
var _matter := ""
## Where every page of the list began, up to the one that is shown.
var _pages: Array[int] = []
## The events that were chosen before, oldest first. The last one is shown.
var _chosen: Array[int] = []
var _list := VBoxContainer.new()
var _story := VBoxContainer.new()
var _story_scroll := ScrollContainer.new()
var _list_scroll := ScrollContainer.new()
var _back: Button
var _older: Button
var _newer: Button


func _ready() -> void:
	layer = 10
	hide()
	Ui.background(self)
	var margin := MarginContainer.new()
	for side: String in ["left", "top", "right", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, 16)
	add_child(margin)
	margin.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var stack := VBoxContainer.new()
	margin.add_child(stack)
	var heading := HBoxContainer.new()
	stack.add_child(heading)
	var title := Ui.label("What happened, and why", &"TitleLabel")
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	heading.add_child(title)
	heading.add_child(Ui.button("Every link", _show_every_link))
	heading.add_child(Ui.button("Close", close))
	var filters := HBoxContainer.new()
	filters.add_child(_choices(LEVELS, func(level: String) -> void: _level = level))
	filters.add_child(VSeparator.new())
	filters.add_child(_choices(MATTERS, func(matter: String) -> void: _matter = matter))
	stack.add_child(filters)
	var sides := HBoxContainer.new()
	sides.size_flags_vertical = Control.SIZE_EXPAND_FILL
	sides.add_theme_constant_override("separation", 24)
	stack.add_child(sides)
	_back = Ui.button("Back", _go_back)
	_older = Ui.button("Older", _show_older)
	_newer = Ui.button("Newer", _show_newer)
	sides.add_child(_column([_newer, _older], _list_scroll, _list, LIST_WIDTH))
	sides.add_child(_column([_back], _story_scroll, _story, 1.0 - LIST_WIDTH))


func open(war: WarSession) -> void:
	_war = war
	_was_paused = war.is_paused()
	war.set_paused(true)
	_chosen.clear()
	show()
	_begin_the_list()
	_show_the_story()


func close() -> void:
	hide()
	_war.set_paused(_was_paused)


## Shows this event with its causes and effects.
func choose(number: int) -> void:
	_chosen.append(number)
	_show_the_story()


func _choices(names: Dictionary[String, String], choose_it: Callable) -> HBoxContainer:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 2)
	var group := ButtonGroup.new()
	for key in names:
		var button := Ui.button(names[key], func() -> void:
			choose_it.call(key)
			_begin_the_list())
		button.toggle_mode = true
		button.button_group = group
		button.button_pressed = key == ""
		row.add_child(button)
	return row


func _column(buttons: Array[Button], scroll: ScrollContainer, content: VBoxContainer, share: float) -> VBoxContainer:
	var column := VBoxContainer.new()
	column.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	column.size_flags_stretch_ratio = share
	var row := HBoxContainer.new()
	for button in buttons:
		row.add_child(button)
	column.add_child(row)
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	content.add_theme_constant_override("separation", 4)
	content.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(content)
	column.add_child(scroll)
	return column


func _begin_the_list() -> void:
	_pages = [_war.event_count()]
	_show_the_list()


func _show_older() -> void:
	var shown := _war.events(_level, _matter, _pages.back(), ON_A_PAGE)
	_pages.append(shown[-1])
	_show_the_list()


func _show_newer() -> void:
	_pages.pop_back()
	_show_the_list()


func _show_the_list() -> void:
	_clear(_list)
	_list_scroll.scroll_vertical = 0
	# One more tells whether there are older ones.
	var events := _war.events(_level, _matter, _pages.back(), ON_A_PAGE + 1)
	_older.disabled = events.size() <= ON_A_PAGE
	_newer.disabled = _pages.size() == 1
	if events.is_empty():
		_list.add_child(Ui.label("Nothing of this kind has happened yet.", &"QuietLabel"))
	for number in events.slice(0, ON_A_PAGE):
		_list.add_child(_row(number, 0))


func _go_back() -> void:
	_chosen.pop_back()
	_show_the_story()


func _show_the_story() -> void:
	_clear(_story)
	_story_scroll.scroll_vertical = 0
	_back.disabled = _chosen.size() < 2
	if _chosen.is_empty():
		_story.add_child(Ui.label("Choose an event to see what led to it and what came of it.", &"QuietLabel"))
		return
	var number: int = _chosen.back()
	var event := _war.event(number)
	_story.add_child(_wrapped(WarText.event(event), &"TitleLabel"))
	_story.add_child(Ui.label("What led to it"))
	_follow(event, "causes", "Nothing in the battle: you decided it." if event.by_the_player else "Nothing before it.")
	_story.add_child(Ui.label("What came of it"))
	_follow(event, "effects", "Nothing so far.")


## Whatever should lead to something else, and whether it has in this War.
func _show_every_link() -> void:
	_chosen.clear()
	_clear(_story)
	_story_scroll.scroll_vertical = 0
	_back.disabled = true
	var links := _war.links()
	for status in STATUSES:
		var those := links.filter(func(link: Dictionary) -> bool: return link.status == status)
		_story.add_child(_wrapped("%s (%d of %d)" % [STATUSES[status], those.size(), links.size()], &"TitleLabel"))
		for link: Dictionary in those:
			var told := "%s → %s" % [link.cause, link.effect]
			if link.causes > 0:
				told += " (%d of %d times)" % [link.led_on, link.causes]
			_story.add_child(_wrapped(told, &"QuietLabel"))


## Lists where these events lead, each one only once.
func _follow(event: Dictionary, way: String, nothing: String) -> void:
	if event[way].is_empty():
		_story.add_child(_wrapped(nothing, &"QuietLabel"))
		return
	_add_steps(event[way], way, 1, {})


func _add_steps(numbers: PackedInt32Array, way: String, step: int, seen: Dictionary) -> void:
	var fresh: Array[int] = []
	for number in numbers:
		if number not in seen:
			seen[number] = true
			fresh.append(number)
	for number: int in fresh.slice(0, SHOWN_AT_ONCE):
		_story.add_child(_row(number, step))
		if step < STEPS_SHOWN:
			var event := _war.event(number) if way == "effects" else _war.event_and_causes(number)
			_add_steps(event[way], way, step + 1, seen)
	if fresh.size() > SHOWN_AT_ONCE:
		_story.add_child(_indented(Ui.label("and %d more" % (fresh.size() - SHOWN_AT_ONCE), &"QuietLabel"), step))


func _row(number: int, step: int) -> Control:
	var button := Ui.button(WarText.event(_war.event_and_causes(number)), choose.bind(number))
	button.alignment = HORIZONTAL_ALIGNMENT_LEFT
	button.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	return _indented(button, step)


func _indented(control: Control, step: int) -> Control:
	var margin := MarginContainer.new()
	margin.add_theme_constant_override("margin_left", INDENT * step)
	margin.add_child(control)
	return margin


func _wrapped(text: String, variation: StringName) -> Label:
	var made := Ui.label(text, variation)
	made.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	return made


func _clear(stack: VBoxContainer) -> void:
	for child in stack.get_children():
		stack.remove_child(child)
		child.queue_free()
