class_name SupremeScreen
extends CanvasLayer
## What the Supreme Commander knows and decides: what the corps go after, and where new men, Supply and aircraft
## go. They see only what the Corps Generals write.

## The number of the picture that the map draws, which no other map has.
const MAP := 5
## What the strip above the map and the bar below it take, in pixels.
const AROUND_THE_MAP := 170.0
const DAY := 86400
const SIZE_OF_A_STEP := Vector2(36.0, 0.0)
const NUMBER := 40.0
## The newest Reports of the whole front that can be read.
const MOST_REPORTS := 40
const RULES := "You know only what the Corps Generals write, every six hours and when something goes wrong. An objective goes to the corps that you choose, or to every corps that can get there. Nobody can get from one part of the border to another. Each corps sends one division after each objective, and obeys, puts off or refuses it, or says that it obeys and doesn't. With dates, nobody attacks before the first day. Until then the division that will attack gets twice its share of new men and Supply. At the end of the last day the Standing of each Corps General rises if the place was taken, and falls if they never attacked. The attack goes on until the place is taken or you call it off. More gives a part of the border twice its usual share, Less half of it, and Nothing none. Aircraft that you send to another corps are on their way for some hours. What you have decided goes on when you take another Post. The mouse wheel zooms the map, and dragging it moves it."
const HOLD := "hold"
const ATTACK := "attack"
const PROMPTS: Dictionary[String, String] = {
	HOLD: "Press the number of the line to hold, counted from the first button. Esc cancels.",
	ATTACK: "Click the Strategic Point to take. Esc cancels.",
}
const IS_FINNISH := "%s is Finnish, as far as the Reports say. Click another Strategic Point, or give it dates. Esc cancels."
const CANT_GET_THERE := "Only these can get there: %s. Click another Strategic Point. Esc cancels."
const PARTS: Dictionary[String, String] = {"isthmus": "Isthmus", "ladoga_karelia": "Ladoga Karelia", "north": "North"}
const SHARES: Dictionary[String, String] = {"nothing": "Nothing", "less": "Less", "usual": "Usual", "more": "More"}

var _war: WarSession
var _map: SupremeMap
var _desk: Desk
var _title := Ui.label("Armed forces", &"TitleLabel")
var _name := Ui.label("", &"SmallLabel")
var _today := Ui.label("")
var _orders: VBoxContainer
var _reports: VBoxContainer
var _every_corps: VBoxContainer
var _shares := GridContainer.new()
var _sends: VBoxContainer
var _prompt: Label
var _flights: Flights
var _repairs := RepairList.new()
## Around what the player has chosen in the list of repairs.
var _marker: MarkedPlace
var _air: AirOverview
var _picking := ""
## The names of the corps that the next objective is for. None means every corps that can get there.
var _to: Array[String] = []
var _has_dates := false
var _from := 0
var _until := 0
## The number of the objective that is being changed, or 0.
var _changes := 0
## The name of the corps or the army whose general may be removed.
var _may_remove := ""
## The aircraft that may go somewhere else.
var _leaves := ""
var _goes_to := ""
var _aircraft := "bombers"
var _many := 1
var _shown := {}


func _ready() -> void:
	_desk = Desk.new(self)
	_desk.top.add_child(OrderStrip.stacked([_title, _name]))
	_today.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_desk.top.add_child(_today)
	_orders = _desk.add_tab(Desk.ORDERS)
	_reports = _desk.add_tab(Desk.REPORTS)
	var air := _desk.add_tab(Desk.AIR)
	_sends = Ui.section(air, "Send aircraft to another corps")
	var fleets := VBoxContainer.new()
	air.add_child(fleets)
	_air = AirOverview.new(fleets)
	var overview := _desk.add_tab(Desk.OVERVIEW)
	_every_corps = VBoxContainer.new()
	overview.add_child(_every_corps)
	_repairs.chosen.connect(func(at: Vector2i) -> void: _marker.mark(at))
	Ui.section(overview, "Repairs").add_child(_repairs)
	Ui.section(overview, "Rules").add_child(Ui.paragraph(RULES, Desk.TEXT_WIDTH, &"QuietLabel"))
	# What it is, and the name and the share of each part of the border.
	_shares.columns = 1 + 2 * PARTS.size()
	_desk.bottom.add_child(_shares)


func show_the_next_tab() -> void:
	_desk.show_the_next_tab()


func begin(war: WarSession, walk: IsthmusWalk) -> void:
	_war = war
	_shown = {}
	if _map != null:
		_map.queue_free()
	_map = SupremeMap.new(walk, MAP)
	_map.can_be_moved = true
	_map.picked.connect(pick)
	_flights = Flights.new(_map.spot, _map.key)
	_map.add_child(_flights)
	_marker = MarkedPlace.new(_map)
	_prompt = _desk.show_map(_map)
	_desk.forget_the_news()
	_may_remove = ""
	_to = []
	_has_dates = false
	_changes = 0
	var supreme := war.supreme()
	_from = supreme.today
	_until = supreme.today
	_leaves = supreme.corps[0].name
	_goes_to = supreme.corps[1].name
	_show_all_of(supreme)
	pick_for("")
	show_war()


func _show_all_of(supreme: Dictionary) -> void:
	var places := PackedVector2Array()
	for corps: Dictionary in supreme.corps:
		for line: Dictionary in corps.lines:
			for course: PackedVector2Array in line.courses:
				places.append_array(course)
	for point: Dictionary in supreme.points:
		places.append(Vector2(point.at))
	_map.looks_at(places, get_viewport().get_visible_rect().size - Vector2(Desk.DOCK_WIDTH, Ui.BAR + AROUND_THE_MAP))


func show_war() -> void:
	var supreme := _war.supreme()
	_map.shows_the_front(supreme, _to, _changes)
	_map.shows_the_enemy(_war.enemy_units(), _war.unix_time())
	_flights.show_flights(_war.flights_in_the_air())
	_repairs.show_repairs(_war, supreme.points)
	var corps: Array = supreme.corps.map(func(one: Dictionary) -> String: return one.name)
	var armies: Array = supreme.armies.map(func(one: Dictionary) -> String: return one.leads)
	# The divisions straight under an army have aircraft of their own.
	_air.show_war(_war, corps + armies, supreme.points)
	if supreme == _shown:
		return
	var before := _shown
	_shown = supreme
	_name.text = supreme.general.name
	_today.text = "%s, day %d of the War" % [WarText.date(supreme.began_at + supreme.today * DAY), supreme.today + 1]
	_forget_what_is_gone()
	# A list that is open would close if it was made anew.
	if before.is_empty() or before.parts != supreme.parts:
		_offer_the_shares()
	if before.is_empty() or _of_the_aircraft(before) != _of_the_aircraft(supreme):
		_offer_the_aircraft()
	_offer_objectives()
	_show_what_came_in()


## Corps come and go, and objectives are called off.
func _forget_what_is_gone() -> void:
	var names: Array = _shown.corps.map(func(one: Dictionary) -> String: return one.name)
	_to = _to.filter(func(one: String) -> bool: return one in names)
	if _leaves not in names:
		_leaves = names[0]
	if _goes_to not in names:
		_goes_to = names[-1]
	if _objective(_changes).is_empty():
		_changes = 0
	_from = maxi(_from, _shown.today) if _changes == 0 else _from
	_until = maxi(_until, maxi(_from, _shown.today))


func _of_the_aircraft(supreme: Dictionary) -> Array:
	return [supreme.on_the_way, supreme.corps.map(func(one: Dictionary) -> Array: return [one.name, one.aircraft])]


## A button for each of these that stays pressed in if it is chosen.
func _choice(text: String, is_chosen: bool, action: Callable, tag := "") -> Button:
	var button := Ui.tagged(text, tag, action, &"ChoiceButton") if tag else Ui.button(text, action, &"ChoiceButton")
	button.toggle_mode = true
	button.button_pressed = is_chosen
	return button


func _list(titles: Array, chosen: int, action: Callable) -> OptionButton:
	var made := OptionButton.new()
	made.focus_mode = Control.FOCUS_NONE
	made.clip_text = true
	made.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	for title: String in titles:
		made.add_item(title)
	made.select(chosen)
	made.item_selected.connect(action)
	return made


func _offer_the_shares() -> void:
	Ui.clear(_shares)
	var kinds := {"New men": ["men", _war.supreme_shares_men], "Supply": ["supply", _war.supreme_shares_supply]}
	for title: String in kinds:
		_shares.add_child(Ui.label(title, &"SmallLabel"))
		for part: Dictionary in _shown.parts:
			_shares.add_child(Ui.label(PARTS[part.name]))
			var give: Callable = kinds[title][1]
			var choice := _list(SHARES.values(), SHARES.keys().find(part[kinds[title][0]]), func(number: int) -> void: give.call(part.name, SHARES.keys()[number]))
			choice.tooltip_text = "How much of it this part of the border gets, next to what it would get"
			_shares.add_child(choice)


func _offer_objectives() -> void:
	Ui.clear(_orders)
	var all := Ui.section(_orders, "Objectives")
	if _shown.objectives.is_empty():
		all.add_child(Ui.label("None yet. Choose who and when, then a place or a line.", &"QuietLabel"))
	for objective: Dictionary in _shown.objectives:
		var button := _choice("%d. %s" % [objective.id, WarText.objective(objective, _shown.began_at)], objective.id == _changes, change.bind(objective.id))
		button.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		button.alignment = HORIZONTAL_ALIGNMENT_LEFT
		button.disabled = objective.is_called_off
		all.add_child(button)
		if objective.is_called_off:
			all.add_child(Ui.label("Called off", &"QuietLabel"))
		for corps: Dictionary in objective.corps:
			all.add_child(Ui.paragraph("%s: %s" % [corps.name, WarText.on_an_objective(corps)], Desk.TEXT_WIDTH, &"QuietLabel"))
	var who := Ui.section(_orders, "Who goes after it")
	var names := HFlowContainer.new()
	names.add_child(_choice("Every corps that can", _to.is_empty(), choose_all))
	for number: int in _shown.corps.size():
		var corps: String = _shown.corps[number].name
		names.add_child(_choice(corps, corps in _to, choose.bind(number), Ui.key_in_a_row(number)))
	who.add_child(names)
	var when := Ui.section(_orders, "When")
	var row := HBoxContainer.new()
	row.add_child(_choice("As soon as they can", not _has_dates, _give_dates.bind(false)))
	row.add_child(_choice("On these days", _has_dates, _give_dates.bind(true)))
	Ui.share(row)
	when.add_child(row)
	if _has_dates:
		when.add_child(_make_a_day("Starts on", _from, func(days: int) -> void: set_days(_from + days, _until)))
		when.add_child(_make_a_day("Captured by", _until, func(days: int) -> void: set_days(_from, _until + days)))
	var what := Ui.section(_orders, "What" if _changes == 0 else "What it is from now on")
	if _changes > 0:
		var answers := HBoxContainer.new()
		answers.add_child(Ui.button("Keep the goal", _write_it_again))
		answers.add_child(Ui.button("Call it off", _call_it_off, &"DangerButton"))
		Ui.share(answers)
		what.add_child(answers)
	var attack := Ui.tagged("Take a place", "A", pick_for.bind(ATTACK), &"TaggedChoice")
	attack.toggle_mode = true
	attack.button_pressed = _picking == ATTACK
	what.add_child(attack)
	var lines := Ui.section(_orders, "Or hold a line (H, then its key)")
	var grid := GridContainer.new()
	grid.columns = 2
	for number: int in _shown.lines.size():
		var button := Ui.tagged(WarText.which_line(_shown.lines[number]), Ui.key_in_a_row(number), _hold.bind(number))
		button.disabled = _has_dates
		button.tooltip_text = "Only a place can have days." if _has_dates else "All their divisions hold this line, and go back to it if they are ahead of it."
		grid.add_child(button)
	Ui.share(grid)
	lines.add_child(grid)


func _make_a_day(title: String, day: int, step: Callable) -> HBoxContainer:
	var row := HBoxContainer.new()
	var label := Ui.label(title)
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(label)
	var shown := Ui.label(WarText.date(_shown.began_at + day * DAY))
	shown.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	shown.custom_minimum_size.x = 130.0
	for days: int in [-1, 1]:
		var button := Ui.button("−" if days < 0 else "+", step.bind(days))
		button.custom_minimum_size = SIZE_OF_A_STEP
		row.add_child(button)
		if days < 0:
			row.add_child(shown)
	return row


## How many aircraft of the chosen kind stand on the ground in the corps that they may leave.
func _can_leave() -> int:
	for corps: Dictionary in _shown.corps:
		if corps.name == _leaves:
			for fleet: Dictionary in corps.aircraft:
				if fleet.aircraft == _aircraft:
					return maxi(fleet.left - fleet.in_the_air - fleet.planned - fleet.elsewhere, 0)
	return 0


func _offer_the_aircraft() -> void:
	Ui.clear(_sends)
	_sends.add_child(HSeparator.new())
	_sends.add_child(Ui.label("Send aircraft to another corps", &"SmallLabel"))
	var names: Array = _shown.corps.map(func(one: Dictionary) -> String: return one.name)
	var kinds: Array = _shown.corps[0].aircraft.map(func(fleet: Dictionary) -> String: return fleet.aircraft)
	_add_a_row("From", _list(names, names.find(_leaves), func(number: int) -> void: choose_aircraft(names[number], _goes_to, _aircraft, _many)))
	_add_a_row("To", _list(names, names.find(_goes_to), func(number: int) -> void: choose_aircraft(_leaves, names[number], _aircraft, _many)))
	_add_a_row("What", _list(kinds.map(func(kind: String) -> String: return AirOverview.KINDS[kind]), kinds.find(_aircraft), func(number: int) -> void: choose_aircraft(_leaves, _goes_to, kinds[number], _many)))
	var can := _can_leave()
	_many = clampi(_many, mini(1, can), can)
	var row := HBoxContainer.new()
	var number := Ui.label("%d of %d" % [_many, can])
	number.custom_minimum_size.x = 2.0 * NUMBER
	var slider := HSlider.new()
	slider.focus_mode = Control.FOCUS_NONE
	slider.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	slider.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	slider.max_value = can
	slider.value = _many
	slider.editable = can > 0
	var send := Ui.button("Send them", _send)
	send.disabled = _many == 0 or _leaves == _goes_to
	slider.value_changed.connect(func(value: float) -> void:
		_many = int(value)
		number.text = "%d of %d" % [_many, can]
		send.disabled = _many == 0 or _leaves == _goes_to)
	row.add_child(number)
	row.add_child(slider)
	row.add_child(send)
	_sends.add_child(row)
	for flight: Dictionary in _shown.on_the_way:
		_sends.add_child(Ui.paragraph("%s: %d on the way to %s, there at %s." % [AirOverview.KINDS[flight.aircraft], flight.many, flight.to, WarText.moment(flight.arrives_at, _war.unix_time())], Desk.TEXT_WIDTH, &"QuietLabel"))


func _add_a_row(title: String, choice: OptionButton) -> void:
	var row := HBoxContainer.new()
	var label := Ui.label(title)
	label.custom_minimum_size.x = NUMBER
	row.add_child(label)
	row.add_child(choice)
	_sends.add_child(row)


func choose_aircraft(leaves: String, goes_to: String, aircraft: String, many: int) -> void:
	_leaves = leaves
	_goes_to = goes_to
	_aircraft = aircraft
	_many = many
	_offer_the_aircraft()


func _send() -> void:
	_war.supreme_sends_aircraft(_leaves, _goes_to, _aircraft, _many)


## The last word of every corps, and what all of them have written, the newest first.
func _show_what_came_in() -> void:
	Ui.clear(_every_corps)
	for army: Dictionary in _shown.armies:
		_every_corps.add_child(Ui.label(army.leads, &"TitleLabel"))
		_show_its_general(army, "")
	var all: Array[Dictionary] = []
	for corps: Dictionary in _shown.corps:
		for report: Dictionary in corps.reports:
			all.append({"from": corps.name, "report": report})
		_every_corps.add_child(Ui.label(corps.name, &"TitleLabel"))
		var last := WarText.of_a_corps(corps.reports[-1]) if corps.reports else "No Report yet."
		_every_corps.add_child(Ui.paragraph("%s, %s. %s" % [PARTS[corps.part], corps.army if corps.army else "straight under you", last], Desk.TEXT_WIDTH, &"QuietLabel"))
		var thinks := " Their Standing with you: %d." % corps.standing
		if corps.has_offended:
			thinks += " They have lied to you or disobeyed."
		_show_its_general(corps.general, thinks)
	_desk.count_the_arrivals(Desk.REPORTS, all.map(func(one: Dictionary) -> int: return one.report.arrived_at))
	all.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.report.arrived_at > b.report.arrived_at)
	Ui.clear(_reports)
	for one: Dictionary in all.slice(0, MOST_REPORTS):
		var written: int = one.report.written_at
		var about := ", about objective %d" % one.report.objective if "objective" in one.report else ""
		_reports.add_child(Ui.label("%s, %s at %s%s" % [one.from, WarText.date(written), WarText.clock(written), about], &"SmallLabel"))
		_reports.add_child(Ui.paragraph(WarText.of_a_corps(one.report), Desk.TEXT_WIDTH))


## Asks once more before the general is removed.
func _show_its_general(general: Dictionary, thinks: String) -> void:
	_every_corps.add_child(Ui.paragraph("%s, skill %d%%.%s" % [general.name, general.skill, thinks], Desk.TEXT_WIDTH))
	if _may_remove != general.leads:
		var button := Ui.button("Remove %s" % general.name, ask_to_remove.bind(general.leads), &"DangerButton")
		button.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
		_every_corps.add_child(button)
		return
	_every_corps.add_child(Ui.label("The others will fear you more."))
	var answers := HBoxContainer.new()
	answers.add_child(Ui.button("Remove them", _remove_the_general, &"DangerButton"))
	answers.add_child(Ui.button("Keep them", ask_to_remove.bind("")))
	Ui.share(answers)
	_every_corps.add_child(answers)


func ask_to_remove(leads: String) -> void:
	_may_remove = leads
	_show_what_came_in()


func _remove_the_general() -> void:
	_war.supreme_removes(_may_remove)
	ask_to_remove("")


## A number key picks a line to hold after H, and a corps otherwise.
func press_number(number: int) -> void:
	if _picking != HOLD:
		if number < _shown.corps.size():
			choose(number)
	elif number < _shown.lines.size():
		_hold(number)


## Adds this corps to those that go after the next objective, or takes it away.
func choose(number: int) -> void:
	var corps: String = _shown.corps[number].name
	if corps in _to:
		_to.erase(corps)
	else:
		_to.append(corps)
	_desk.show_tab(Desk.ORDERS)
	_picks_now()


func choose_all() -> void:
	_to.clear()
	_picks_now()


func _give_dates(has_dates: bool) -> void:
	_has_dates = has_dates
	if has_dates and _picking == HOLD:
		_picking = ""
	_picks_now()


## The first day is never over yet, and the last one never before it.
func set_days(from: int, until: int) -> void:
	_from = maxi(from, _shown.today)
	_until = maxi(until, _from)
	_picks_now()


func _objective(id: int) -> Dictionary:
	for objective: Dictionary in _shown.objectives:
		if objective.id == id and not objective.is_called_off:
			return objective
	return {}


## What is chosen from now on is for this objective, or for a new one if it is pressed again.
func change(id: int) -> void:
	_changes = 0 if id == _changes else id
	_to = []
	_has_dates = false
	_from = _shown.today
	_until = _shown.today
	var objective := _objective(_changes)
	if objective:
		_to.assign(objective.corps.map(func(one: Dictionary) -> String: return one.name))
		_has_dates = "from" in objective
		_from = objective.get("from", _from)
		_until = objective.get("until", _until)
	_picking = ""
	_picks_now()


## The next click on the map or the next number is for this, or for nothing but choosing corps.
func pick_for(task: String) -> void:
	_picking = "" if task == _picking or task == HOLD and _has_dates else task
	_picks_now()


func _picks_now() -> void:
	_desk.show_prompt(_picking != "")
	if _picking:
		_prompt.text = PROMPTS[_picking]
	if _shown:
		_map.shows_the_front(_shown, _to, _changes)
		_offer_objectives()


func pick(at: Vector2) -> void:
	if _picking != ATTACK:
		var there := _map.corps_at(at)
		if there:
			choose(_shown.corps.find_custom(func(one: Dictionary) -> bool: return one.name == there))
		return
	var point := _point_at(at)
	if point.is_empty():
		return
	if not _has_dates and _map.is_finnish(point):
		_prompt.text = IS_FINNISH % point.name
		return
	var aim := {"to": point.at}
	if _has_dates:
		aim.merge({"from": _from, "until": _until})
	_write(aim, point.corps)


func _point_at(at: Vector2) -> Dictionary:
	var nearest := {}
	var away := ArmyScreen.CLOSE_ENOUGH * _map.metres
	for point: Dictionary in _shown.points:
		if Vector2(point.at).distance_to(at) <= away:
			away = Vector2(point.at).distance_to(at)
			nearest = point
	return nearest


func _hold(line: int) -> void:
	_write({"line": line}, PackedStringArray(_shown.corps.map(func(one: Dictionary) -> String: return one.name)))


## Writes it to those who were chosen, if all of them are among those who can do it.
func _write(aim: Dictionary, can: PackedStringArray) -> void:
	var to := PackedStringArray(_to) if _to else can
	if Array(to).any(func(one: String) -> bool: return one not in can):
		_desk.show_prompt(true)
		_prompt.text = CANT_GET_THERE % ", ".join(can)
		return
	if _changes > 0:
		_war.supreme_changes(_changes, aim, to)
	else:
		_war.supreme_marks(aim, to)
	_changes = 0
	_to = []
	_picking = ""
	_picks_now()


## The same place or line for whoever is chosen now, on the days that are chosen now.
func _write_it_again() -> void:
	var objective := _objective(_changes)
	if "line" in objective:
		_has_dates = false
		_hold(objective.line)
		return
	var aim := {"to": objective.to}
	if _has_dates:
		aim.merge({"from": _from, "until": _until})
	var point: Dictionary = _shown.points.filter(func(one: Dictionary) -> bool: return one.at == objective.to)[0]
	_write(aim, point.corps)


func _call_it_off() -> void:
	_war.supreme_calls_off(_changes)
	change(_changes)


## How far down the map begins.
func map_from() -> float:
	return _desk.map_from()
