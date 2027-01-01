class_name Desk
extends RefCounted
## The screen that every general has. A strip at the top says who they are and what they were ordered, a dock on
## the right shows one tab at a time, a bar below the map holds what goes for everyone, and the map has the rest.

const ORDERS := "Orders"
const REPORTS := "Reports"
const OVERVIEW := "Overview"
const AIR := "Air"
const DOCK_WIDTH := 400.0
## How wide text in the dock gets, clear of its scroll bar.
const TEXT_WIDTH := 356.0
const BEFORE_ALL_TIMES := -(1 << 62)
const LINE := 1
const NEWS_FROM_THE_EDGE := 4.0
const PROMPT_WIDTH := 620.0

var top := HBoxContainer.new()
var bottom: VBoxContainer
## Around the map. The prompt lies on top of it.
var map_place := MarginContainer.new()

var _dock: VBoxContainer
var _tab_buttons := HBoxContainer.new()
var _tabs: Dictionary[String, ScrollContainer] = {}
var _openers: Dictionary[String, Button] = {}
var _shown := ""
var _prompt := Ui.paragraph("", PROMPT_WIDTH, &"PromptLabel")
var _prompt_panel: PanelContainer
## How much news each tab had when the player last looked at it, and has now.
var _read: Dictionary[String, int] = {}
var _news: Dictionary[String, int] = {}
## When the newest of it came in.
var _newest: Dictionary[String, int] = {}


func _init(screen: CanvasLayer) -> void:
	Ui.background(screen)
	var columns := HBoxContainer.new()
	columns.add_theme_constant_override("separation", LINE)
	screen.add_child(columns)
	columns.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	columns.offset_top = Ui.BAR + LINE
	var left := VBoxContainer.new()
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.add_theme_constant_override("separation", LINE)
	columns.add_child(left)
	top.add_theme_constant_override("separation", 28)
	Ui.stack_in(left, &"StripPanel").add_child(top)
	map_place.size_flags_vertical = Control.SIZE_EXPAND_FILL
	left.add_child(map_place)
	_prompt.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	var prompted := Ui.stack_in(map_place, &"PromptPanel")
	prompted.add_child(_prompt)
	_prompt_panel = prompted.get_parent()
	_prompt_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_prompt_panel.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	_prompt_panel.size_flags_vertical = Control.SIZE_SHRINK_END
	_prompt_panel.hide()
	bottom = Ui.stack_in(left, &"StripPanel")
	_dock = Ui.stack_in(columns, &"DockPanel")
	_dock.custom_minimum_size.x = DOCK_WIDTH - 32.0
	_tab_buttons.add_theme_constant_override("separation", 0)
	_dock.add_child(_tab_buttons)


## Puts the map in its place. Returns what asks the player for a place on it.
func show_map(map: Control) -> Label:
	map_place.add_child(map)
	map_place.move_child(_prompt_panel, -1)
	return _prompt


func show_prompt(shows: bool) -> void:
	_prompt_panel.visible = shows


## Adds a tab to the dock, and returns what it holds. The first one is shown.
func add_tab(title: String) -> VBoxContainer:
	var opener := Ui.tagged(title, "", show_tab.bind(title), &"TabButton")
	opener.alignment = HORIZONTAL_ALIGNMENT_CENTER
	opener.toggle_mode = true
	opener.tooltip_text = "Key N goes through the tabs"
	opener.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	# A longer name gets more room, and the number of news beside it stays clear of it.
	opener.size_flags_stretch_ratio = title.length() + 4.0
	(opener.get_child(0) as Label).offset_right = -NEWS_FROM_THE_EDGE
	_openers[title] = opener
	_tab_buttons.add_child(opener)
	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_dock.add_child(scroll)
	var stack := VBoxContainer.new()
	stack.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	stack.add_theme_constant_override("separation", 10)
	scroll.add_child(stack)
	_tabs[title] = scroll
	show_tab(_shown if _shown else title)
	return stack


func show_tab(title: String) -> void:
	_shown = title
	for other in _tabs:
		_tabs[other].visible = other == title
		_openers[other].set_pressed_no_signal(other == title)
	if title in _news:
		count_the_news(title, _news[title])


## Some battles have nothing to show in a tab.
func offer_tab(title: String, is_offered: bool) -> void:
	_openers[title].visible = is_offered
	if title == _shown and not is_offered:
		show_the_next_tab()


func show_the_next_tab() -> void:
	var titles := _tabs.keys().filter(func(title: String) -> bool: return title == _shown or _openers[title].visible)
	show_tab(titles[(titles.find(_shown) + 1) % titles.size()])


## Shows how much has come in since the player last looked at this tab.
func count_the_news(title: String, all: int) -> void:
	_news[title] = all
	if title == _shown or title not in _read or all < _read[title]:
		_read[title] = all
	var unread: int = all - _read[title]
	(_openers[title].get_child(0) as Label).text = str(unread) if unread else ""


## The same for a list that keeps only the newest ones, from the times at which they came in.
func count_the_arrivals(title: String, times: Array) -> void:
	# The war was before 1970, so its times are below zero.
	var newest: int = _newest.get(title, BEFORE_ALL_TIMES)
	var fresh := times.filter(func(time: int) -> bool: return time > newest).size()
	_newest[title] = times.reduce(func(last: int, time: int) -> int: return maxi(last, time), newest)
	count_the_news(title, _news.get(title, 0) + fresh)


## Whatever came in before now is old news, in another War or another Post.
func forget_the_news() -> void:
	_read.clear()
	_news.clear()
	_newest.clear()


## How far down the map begins.
func map_from() -> float:
	return map_place.global_position.y
