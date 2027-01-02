class_name ArmyScreen
extends CanvasLayer
## What the General of the Army knows and decides. They see only what their Corps Generals write.

## The number of the picture that the map draws, which no other map has.
const MAP := 4
## What the strip above the map and the bar below it take, in pixels.
const AROUND_THE_MAP := 130.0
const RULES := "You know only what your Corps Generals write, every six hours and when something goes wrong. They know only what their Division Generals write, so mistakes and lies add up. Red signs are enemies whom they have reported, somewhere in the circle around the sign. Two divisions of the same Soviet corps with known names make it known too, and a question mark is a unit that nobody knows the name of. Your generals obey, put off or refuse your Orders, or say that they obey and don't. A division changes its corps within half an hour, and every corps keeps at least one. A division in your reserve waits where it is until you put it under a corps. The corps with the main effort gets twice its share of new men, and its divisions dare to attack a stronger enemy. Every evening at 21:00 the Supreme Commander judges the army by the last Order and writes the next one. It went well if most divisions have no enemy behind their line. Below 25 Standing you lose the army. Time goes on at night. The mouse wheel zooms the map, and dragging it moves it."
## What is picked next, with a number key for a line and on the map for anything else.
const HOLD := "hold"
const ATTACK := "attack"
const GIVE := "give"
const PROMPTS: Dictionary[String, String] = {
	HOLD: "Press the number of the line that the %s should hold, counted from the first button. Esc cancels.",
	ATTACK: "Click the Strategic Point that the %s should take. Esc cancels.",
	GIVE: "Click the corps that the %s should go to, or a button under its name. Esc cancels.",
}
const RESERVE := "Your reserve"
## The newest Reports of the whole army that can be read.
const MOST_REPORTS := 40
## A click this close to a Strategic Point picks it, in pixels.
const CLOSE_ENOUGH := 24.0

var _war: WarSession
var _map: ArmyMap
var _desk: Desk
var _strip: OrderStrip
var _title := Ui.label("", &"TitleLabel")
## How each corps is, in a line or two.
var _every_corps: VBoxContainer
var _main_effort: HBoxContainer
var _choices: HFlowContainer
var _name: Label
var _last: Label
var _told: Label
var _lines: GridContainer
var _attack: Button
var _divisions: VBoxContainer
var _remove: Button
## Asks once more before a general is removed.
var _sure: VBoxContainer
var _prompt: Label
var _reports: VBoxContainer
var _flights: Flights
var _repairs := RepairList.new()
## Around what the player has chosen in the list of repairs.
var _marker: MarkedPlace
var _air: AirOverview
var _chosen := ""
var _picking := ""
## The number of the division that goes somewhere else next.
var _moves := -1
var _shown := {}


func _ready() -> void:
	_desk = Desk.new(self)
	_strip = OrderStrip.new(_desk.top, _title)
	_build_the_chosen(_desk.add_tab(Desk.ORDERS))
	_reports = _desk.add_tab(Desk.REPORTS)
	_air = AirOverview.new(_desk.add_tab(Desk.AIR))
	var overview := _desk.add_tab(Desk.OVERVIEW)
	_every_corps = VBoxContainer.new()
	overview.add_child(_every_corps)
	_repairs.chosen.connect(func(at: Vector2i) -> void: _marker.mark(at))
	Ui.section(overview, "Repairs").add_child(_repairs)
	Ui.section(overview, "Rules").add_child(Ui.paragraph(RULES, Desk.TEXT_WIDTH, &"QuietLabel"))
	_main_effort = HBoxContainer.new()
	_desk.bottom.add_child(_main_effort)


func _build_the_chosen(stack: VBoxContainer) -> void:
	_choices = HFlowContainer.new()
	stack.add_child(_choices)
	_name = Ui.paragraph("", Desk.TEXT_WIDTH, &"TitleLabel")
	stack.add_child(_name)
	_last = Ui.paragraph("", Desk.TEXT_WIDTH)
	stack.add_child(_last)
	_told = Ui.paragraph("", Desk.TEXT_WIDTH, &"QuietLabel")
	stack.add_child(_told)
	_lines = GridContainer.new()
	_lines.columns = 2
	Ui.section(stack, "Hold a line, from the border to the rear (H, then its key)").add_child(_lines)
	_attack = Ui.tagged("Attack", "A", pick_for.bind(ATTACK), &"TaggedChoice")
	_attack.toggle_mode = true
	Ui.section(stack, "Or take a place").add_child(_attack)
	_divisions = VBoxContainer.new()
	stack.add_child(_divisions)
	var general := Ui.section(stack, "Its general")
	_remove = Ui.button("Remove the general", _ask_to_remove.bind(true), &"DangerButton")
	general.add_child(_remove)
	_sure = VBoxContainer.new()
	_sure.add_child(Ui.label("The others will fear you more."))
	var answers := HBoxContainer.new()
	answers.add_child(Ui.button("Remove them", _remove_the_general, &"DangerButton"))
	answers.add_child(Ui.button("Keep them", _ask_to_remove.bind(false)))
	Ui.share(answers)
	_sure.add_child(answers)
	general.add_child(_sure)


func show_the_next_tab() -> void:
	_desk.show_the_next_tab()


func begin(war: WarSession, walk: IsthmusWalk) -> void:
	_war = war
	_shown = {}
	if _map != null:
		_map.queue_free()
	_map = ArmyMap.new(walk, MAP)
	_map.can_be_moved = true
	_map.picked.connect(pick)
	_flights = Flights.new(_map.spot, _map.key)
	_map.add_child(_flights)
	_marker = MarkedPlace.new(_map)
	_prompt = _desk.show_map(_map)
	_desk.forget_the_news()
	var army := war.army()
	_chosen = army.corps[0].name
	_show_all_of(army)
	pick_for("")
	show_war()


func _show_all_of(army: Dictionary) -> void:
	var places := PackedVector2Array()
	for corps: Dictionary in army.corps:
		for line: Dictionary in corps.lines:
			if line.name == corps.reports[-1].line:
				for course: PackedVector2Array in line.courses:
					places.append_array(course)
	_map.looks_at(places, get_viewport().get_visible_rect().size - Vector2(Desk.DOCK_WIDTH, Ui.BAR + AROUND_THE_MAP))


func show_war() -> void:
	var army := _war.army()
	_map.shows_the_army(army, _chosen)
	_map.shows_the_enemy(_war.enemy_units(), _war.unix_time())
	_flights.show_flights(_war.flights_in_the_air(), _war.ships_in_sight())
	_repairs.show_repairs(_war, army.points)
	var corps: Array = army.corps.map(func(one: Dictionary) -> String: return one.name)
	# The divisions in the reserve have aircraft of their own.
	_air.show_war(_war, corps + [army.name], army.points)
	if army == _shown:
		return
	_shown = army
	_title.text = army.name
	_strip.show_who_commands(army, army.supreme_commander, "army")
	_offer_the_main_effort()
	_offer_every_corps()
	_show_the_chosen()
	_show_what_came_in()


func _offer_the_main_effort() -> void:
	Ui.clear(_main_effort)
	_main_effort.add_child(Ui.label("Main effort", &"SmallLabel"))
	var names: Array = _shown.corps.map(func(corps: Dictionary) -> String: return corps.name)
	for corps: String in names + [""]:
		var button := Ui.button(corps if corps else "Nowhere", _war.army_puts_the_main_effort.bind(corps))
		button.toggle_mode = true
		button.button_pressed = corps == _shown.main_effort
		button.tooltip_text = "No corps comes before the others." if corps.is_empty() else "The %s gets twice its share of new men, and dares to attack a stronger enemy." % corps
		_main_effort.add_child(button)


func _offer_every_corps() -> void:
	Ui.clear(_choices)
	for number: int in _shown.corps.size():
		var corps: Dictionary = _shown.corps[number]
		var button := Ui.button(corps.name, choose.bind(number), &"ChoiceButton")
		button.toggle_mode = true
		button.button_pressed = corps.name == _chosen
		_choices.add_child(button)


## The corps that Orders go to. One whose last division has gone isn't there any more.
func _corps() -> Dictionary:
	for corps: Dictionary in _shown.corps:
		if corps.name == _chosen:
			return corps
	_chosen = _shown.corps[0].name
	return _shown.corps[0]


func _show_the_chosen() -> void:
	var corps := _corps()
	_name.text = WarText.commander(corps.general)
	_last.text = WarText.of_a_corps(corps.reports[-1]) if corps.reports else "No Report yet."
	_last.text += "\nTheir Standing with you: %d." % corps.standing
	if corps.has_offended:
		_last.text += " They have lied to you or disobeyed."
	_told.text = "You have given no Order."
	if corps.told:
		_told.text = "Your last Order, %s: %s." % [WarText.clock(corps.told.written_at), WarText.goal(corps.told)]
	Ui.clear(_lines)
	for number: int in corps.lines.size():
		var line: Dictionary = corps.lines[number]
		var button := Ui.tagged(line.name, Ui.key_in_a_row(number), _hold.bind(number))
		button.tooltip_text = WarText.which_line(line)
		_lines.add_child(button)
	Ui.share(_lines)
	_attack.set_pressed_no_signal(_picking == ATTACK)
	Ui.clear(_divisions)
	_show_divisions("Its divisions", corps.name)
	_show_divisions(RESERVE, "")


## Every division under this corps, or in the reserve. Whoever is clicked can go somewhere else.
func _show_divisions(title: String, corps: String) -> void:
	var its: Array = _shown.divisions.filter(func(division: Dictionary) -> bool: return division.corps == corps)
	var stack := Ui.section(_divisions, title)
	if its.is_empty():
		stack.add_child(Ui.label("No division", &"QuietLabel"))
	for division: Dictionary in its:
		var button := Ui.button(division.name, move.bind(division.number), &"TaggedChoice")
		button.toggle_mode = true
		button.button_pressed = division.number == _moves
		button.disabled = division.can_go_to.is_empty()
		button.tooltip_text = "Every corps keeps at least one division." if button.disabled else "Put it somewhere else"
		stack.add_child(button)
		if "goes_to" in division:
			stack.add_child(Ui.label("Goes to the %s soon" % division.goes_to if division.goes_to else "Joins your reserve soon", &"QuietLabel"))
		if division.number == _moves:
			var places := HFlowContainer.new()
			for to: String in division.can_go_to:
				places.add_child(Ui.button("To the %s" % to if to else "To your reserve", _give.bind(to)))
			stack.add_child(places)


## The last word of every corps, and what all of them have written, the newest first.
func _show_what_came_in() -> void:
	Ui.clear(_every_corps)
	var all: Array[Dictionary] = []
	for corps: Dictionary in _shown.corps:
		for report: Dictionary in corps.reports:
			all.append({"from": corps.name, "report": report})
		_every_corps.add_child(Ui.label(corps.name, &"TitleLabel"))
		var last := WarText.of_a_corps(corps.reports[-1]) if corps.reports else "No Report yet."
		_every_corps.add_child(Ui.paragraph(last, Desk.TEXT_WIDTH, &"QuietLabel"))
	_desk.count_the_arrivals(Desk.REPORTS, all.map(func(one: Dictionary) -> int: return one.report.arrived_at))
	all.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.report.arrived_at > b.report.arrived_at)
	Ui.clear(_reports)
	for one: Dictionary in all.slice(0, MOST_REPORTS):
		var written: int = one.report.written_at
		_reports.add_child(Ui.label("%s, %s at %s" % [one.from, WarText.date(written), WarText.clock(written)], &"SmallLabel"))
		_reports.add_child(Ui.paragraph(WarText.of_a_corps(one.report), Desk.TEXT_WIDTH))


## A number key picks a line to hold after H, and a corps otherwise.
func press_number(number: int) -> void:
	if _picking != HOLD:
		choose(number)
	elif number < _corps().lines.size():
		_hold(number)


## Chooses a corps by its place in the list.
func choose(number: int) -> void:
	if number >= _shown.corps.size():
		return
	_desk.show_tab(Desk.ORDERS)
	_chosen = _shown.corps[number].name
	pick_for("")


## The next click on the map is for this, or for nothing but choosing a corps.
func pick_for(task: String) -> void:
	_picking = "" if task == _picking else task
	_moves = -1
	_picks_now()


## Asks where this division should go, or leaves it where it is.
func move(division: int) -> void:
	_moves = -1 if division == _moves else division
	_picking = GIVE if _moves >= 0 else ""
	_picks_now()


func _picks_now() -> void:
	_desk.show_prompt(_picking != "")
	if _shown:
		if _picking:
			_prompt.text = PROMPTS[_picking] % (_division_that_moves().name if _picking == GIVE else _corps().name)
		_offer_every_corps()
		_show_the_chosen()
	_ask_to_remove(false)


func _division_that_moves() -> Dictionary:
	var its: Array = _shown.divisions.filter(func(division: Dictionary) -> bool: return division.number == _moves)
	return its[0]


func pick(at: Vector2) -> void:
	var there := _map.corps_at(at)
	match _picking:
		"" when there:
			_desk.show_tab(Desk.ORDERS)
			_chosen = there
		ATTACK:
			var point := _point_at(at)
			if point.is_empty():
				return
			_war.army_attacks(_chosen, point.at)
		GIVE:
			if there not in _division_that_moves().can_go_to or there.is_empty():
				return
			_war.army_gives(_moves, there)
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
	_war.army_holds(_chosen, line)
	pick_for("")


func _give(to: String) -> void:
	_war.army_gives(_moves, to)
	pick_for("")


func _ask_to_remove(asks: bool) -> void:
	_remove.visible = not asks
	_sure.visible = asks


func _remove_the_general() -> void:
	_war.army_removes(_chosen)
	_ask_to_remove(false)


## How far down the map begins.
func map_from() -> float:
	return _desk.map_from()
