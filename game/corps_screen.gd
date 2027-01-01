class_name CorpsScreen
extends CanvasLayer
## What a Corps General knows and decides. They see only what their Division Generals write.

const SIDE_WIDTH := 520.0
const TOP_BAR := 60.0
const BOTTOM_BAR := 44.0
## The number of the picture that the map draws, which no other map has.
const MAP := 3
## The map shows this much around the divisions when it opens, in metres.
const AROUND := 9000.0
const RULES := "You know only what your Division Generals write, every six hours and when something goes wrong. They can miscount, exaggerate, or hide bad news if they fear you. They obey, put off or refuse your Orders, or say that they obey and don't. A general whom you remove is replaced at once, and the others fear you more. Every evening at 21:00 the General of the Army judges the corps by the last Order and writes the next one. Below 25 Standing you lose the corps. Time goes on at night. The mouse wheel zooms the map, and dragging it moves it."
## What is picked next, with a number key for a line and on the map for anything else.
const HOLD := "hold"
const ATTACK := "attack"
const RELIEVE := "relieve"
const WAIT := "wait"
const PROMPTS: Dictionary[String, String] = {
	HOLD: "Press the number of the line that the %s should hold, counted from the first button. Esc cancels.",
	ATTACK: "Click the Strategic Point that the %s should take. Esc cancels.",
	RELIEVE: "Click the division whose line the %s should take over. That one fills up behind the front, and comes back later. Esc cancels.",
	WAIT: "Click the division behind which the %s should wait as a reserve, or its own sign. Its line is open then. Esc cancels.",
}
## A click this close to a Strategic Point picks it, in pixels.
const CLOSE_ENOUGH := 24.0

var _war: WarSession
var _map: CorpsMap
var _map_place: PanelContainer
var _title: Label
var _order: Label
var _rules: Label
var _army: Label
var _ask: Button
var _choices: HFlowContainer
var _name: Label
var _last: Label
var _told: Label
var _lines: HFlowContainer
var _tasks: Dictionary[String, Button] = {}
var _remove: Button
## Asks once more before a general is removed.
var _sure: HBoxContainer
var _prompt: Label
var _reports: VBoxContainer
var _chosen := -1
var _picking := ""
var _shown := {}


func _ready() -> void:
	Ui.background(self)
	var margin := MarginContainer.new()
	add_child(margin)
	margin.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	for side: String in ["left", "right", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, 16)
	margin.add_theme_constant_override("margin_top", int(TOP_BAR) + 12)
	var columns := HBoxContainer.new()
	columns.add_theme_constant_override("separation", 20)
	margin.add_child(columns)
	columns.add_child(_build_the_map())
	columns.add_child(_build_the_side())


func _build_the_map() -> VBoxContainer:
	var left := VBoxContainer.new()
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var top := HBoxContainer.new()
	_title = Ui.label("", &"TitleLabel")
	top.add_child(_title)
	top.add_child(Ui.button("Rules", func() -> void: _rules.visible = not _rules.visible))
	left.add_child(top)
	_order = Ui.paragraph("", 0.0)
	left.add_child(_order)
	_rules = Ui.paragraph(RULES, 0.0, &"QuietLabel")
	_rules.hide()
	left.add_child(_rules)
	_map_place = PanelContainer.new()
	_map_place.size_flags_vertical = Control.SIZE_EXPAND_FILL
	left.add_child(_map_place)
	var below := Control.new()
	below.custom_minimum_size.y = BOTTOM_BAR
	left.add_child(below)
	return left


func _build_the_side() -> VBoxContainer:
	var side := VBoxContainer.new()
	side.custom_minimum_size.x = SIDE_WIDTH
	_ask = Ui.button("Ask the army for a division", func() -> void: _war.corps_asks_for_a_division())
	_ask.tooltip_text = "The General of the Army lends you a division of the army's reserve, or says why not."
	side.add_child(_ask)
	_army = Ui.paragraph("", SIDE_WIDTH)
	side.add_child(_army)
	_choices = HFlowContainer.new()
	side.add_child(_choices)
	_name = Ui.paragraph("", SIDE_WIDTH, &"TitleLabel")
	side.add_child(_name)
	_last = Ui.paragraph("", SIDE_WIDTH)
	side.add_child(_last)
	_told = Ui.paragraph("", SIDE_WIDTH)
	side.add_child(_told)
	_lines = HFlowContainer.new()
	side.add_child(_lines)
	var tasks := HFlowContainer.new()
	for task: Array in [[ATTACK, "Attack", "A"], [RELIEVE, "Take over a line", "R"], [WAIT, "Wait in reserve", "W"]]:
		var button := Ui.button(task[1], pick_for.bind(task[0]))
		button.tooltip_text = "Key %s" % task[2]
		button.toggle_mode = true
		_tasks[task[0]] = button
		tasks.add_child(button)
	side.add_child(tasks)
	_remove = Ui.button("Remove the general", _ask_to_remove.bind(true))
	_remove.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	side.add_child(_remove)
	_sure = HBoxContainer.new()
	_sure.add_child(Ui.label("The others will fear you more."))
	_sure.add_child(Ui.button("Remove them", _remove_the_general))
	_sure.add_child(Ui.button("Keep them", _ask_to_remove.bind(false)))
	side.add_child(_sure)
	_prompt = Ui.paragraph("", SIDE_WIDTH)
	_prompt.add_theme_color_override("font_color", CorpsMap.CHOSEN)
	side.add_child(_prompt)
	side.add_child(Ui.label("Reports", &"TitleLabel"))
	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	side.add_child(scroll)
	_reports = VBoxContainer.new()
	_reports.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(_reports)
	return side


func begin(war: WarSession, walk: IsthmusWalk) -> void:
	_war = war
	_shown = {}
	if _map != null:
		_map.queue_free()
	_map = CorpsMap.new(walk, MAP)
	_map.can_be_moved = true
	_map.picked.connect(pick)
	_map_place.add_child(_map)
	var corps := war.corps()
	_chosen = corps.divisions[0].number
	_show_all_of(corps)
	pick_for("")
	show_war()


func _show_all_of(corps: Dictionary) -> void:
	var around := Rect2(Vector2(corps.points[0].at), Vector2.ZERO)
	for point: Dictionary in corps.points:
		around = around.expand(Vector2(point.at))
	around = around.grow(AROUND)
	_map.middle = around.get_center()
	var room := get_viewport().get_visible_rect().size - Vector2(SIDE_WIDTH + 52.0, TOP_BAR + 200.0)
	_map.metres = maxf(around.size.x / room.x, around.size.y / room.y)


func show_war() -> void:
	var corps := _war.corps()
	_map.shows_the_corps(corps, _chosen)
	if corps == _shown:
		return
	_shown = corps
	_show_the_army(corps)
	_offer_the_divisions(corps)
	_show_the_chosen()


func _show_the_army(corps: Dictionary) -> void:
	_title.text = "%s, %s. Standing %d" % [corps.name, corps.general.name, corps.standing]
	var lines: PackedStringArray = []
	if corps.order:
		lines.append("Order from %s: %s" % [corps.army.name, WarText.for_the_corps(corps.order)])
	else:
		lines.append("%s writes the first Order this evening." % corps.army.name)
	if corps.judged:
		lines.append("The last one. " + WarText.judged(corps.judged))
	_order.text = "\n".join(lines)
	_ask.disabled = corps.waits_for_an_answer
	_army.text = "%s has to answer your request." % corps.army.name if corps.waits_for_an_answer else WarText.army_answer(corps)
	_army.visible = _army.text != ""


func _offer_the_divisions(corps: Dictionary) -> void:
	_clear(_choices)
	for number: int in corps.divisions.size():
		var division: Dictionary = corps.divisions[number]
		var button := Ui.button(division.name, choose.bind(number))
		button.toggle_mode = true
		button.button_pressed = division.number == _chosen
		_choices.add_child(button)


func _clear(box: Container) -> void:
	for old in box.get_children():
		box.remove_child(old)
		old.queue_free()


## The division that Orders go to.
func _division() -> Dictionary:
	for division: Dictionary in _shown.divisions:
		if division.number == _chosen:
			return division
	_chosen = _shown.divisions[0].number
	return _shown.divisions[0]


func _show_the_chosen() -> void:
	var division := _division()
	_name.text = WarText.commander(division.general)
	_last.text = "No Report yet."
	if division.reports:
		_last.text = WarText.of_a_division(division.reports[-1])
	_last.text += "\nTheir Standing with you: %d." % division.standing
	if division.has_offended:
		_last.text += " They have lied to you or disobeyed."
	_told.text = "You have given no Order."
	if division.told:
		_told.text = "Your last Order, %s: %s." % [WarText.clock(division.told.written_at), WarText.goal(division.told)]
	_clear(_lines)
	_lines.add_child(Ui.label("Hold", &"QuietLabel"))
	for number: int in division.lines.size():
		var line := Ui.button(division.lines[number].name.trim_prefix("the ").replace("line", "").capitalize(), _hold.bind(number))
		line.tooltip_text = "Hold this line. Key H, then %d." % (number + 1)
		_lines.add_child(line)
	for task in _tasks:
		_tasks[task].set_pressed_no_signal(task == _picking)
	_tasks[RELIEVE].disabled = _shown.divisions.size() < 2
	_clear(_reports)
	var reports: Array = division.reports.duplicate()
	reports.reverse()
	for report: Dictionary in reports:
		var text := "%s, %s. %s" % [WarText.date(report.written_at), WarText.clock(report.written_at), WarText.of_a_division(report)]
		_reports.add_child(Ui.paragraph(text, 0.0))


## A number key picks a line to hold after H, and a division otherwise.
func press_number(number: int) -> void:
	if _picking != HOLD:
		choose(number)
	elif number < _division().lines.size():
		_hold(number)


## Chooses a division by its place in the list.
func choose(number: int) -> void:
	if number >= _shown.divisions.size():
		return
	_chosen = _shown.divisions[number].number
	pick_for("")


## The next click on the map is for this, or for nothing but choosing a division.
func pick_for(task: String) -> void:
	_picking = "" if task == _picking else task
	_prompt.visible = _picking != ""
	if _shown:
		if _picking:
			_prompt.text = PROMPTS[_picking] % _division().name
		_offer_the_divisions(_shown)
		_show_the_chosen()
	_ask_to_remove(false)


func pick(at: Vector2) -> void:
	var there := _map.division_at(at)
	match _picking:
		"" when there >= 0:
			_chosen = there
		ATTACK:
			var point := _point_at(at)
			if point.is_empty():
				return
			_war.corps_attacks(_chosen, point.division, point.at)
		RELIEVE:
			if there < 0 or there == _chosen:
				return
			_war.corps_relieves(_chosen, there)
		WAIT:
			if there < 0:
				return
			_war.corps_waits_behind(_chosen, there)
	pick_for("")


func _point_at(at: Vector2) -> Dictionary:
	var nearest := {}
	var away := CLOSE_ENOUGH * _map.metres
	for point: Dictionary in _shown.points:
		if Vector2(point.at).distance_to(at) <= away:
			away = Vector2(point.at).distance_to(at)
			nearest = point
	return nearest


func _hold(line: int) -> void:
	_war.corps_holds(_chosen, line)
	pick_for("")


func _ask_to_remove(asks: bool) -> void:
	_remove.visible = not asks
	_sure.visible = asks


func _remove_the_general() -> void:
	_war.corps_removes(_chosen)
	_ask_to_remove(false)
