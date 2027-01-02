class_name CorpsScreen
extends CanvasLayer
## What a Corps General knows and decides. They see only what their Division Generals write.

signal takes_corps(name: String)

## The number of the picture that the map draws, which no other map has.
const MAP := 3
## What the strip above the map and the bar below it take, in pixels.
const AROUND_THE_MAP := 130.0
const RULES := "You know only what your Division Generals write, every six hours and when something goes wrong. They can miscount, exaggerate, or hide bad news if they fear you. Red signs are enemies whom your aircraft, or the Patrols and companies of your divisions, have reported. They are somewhere in the circle around the sign, and smaller units add up to divisions. A question mark is one that nobody knows the name of. Your generals obey, put off or refuse your Orders, or say that they obey and don't. A general whom you remove is replaced at once, and the others fear you more. Every evening at 21:00 the General of the Army judges the corps by the last Order and writes the next one. Below 25 Standing you lose the corps. Time goes on at night. All aircraft of the corps are yours to send, now or at a day and time that you choose, and your divisions have to ask you for them, each once a day for every kind. More bombers destroy more, and darkness and bad weather each take up to half of the chance to hit. Without an answer within 15 minutes they get none. Bombs cut railways and destroy what lies in depots. The mouse wheel zooms the map, and dragging it moves it."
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
## The newest Reports of the whole corps that can be read.
const MOST_REPORTS := 40
## A click this close to a Strategic Point picks it, in pixels.
const CLOSE_ENOUGH := 24.0

var _war: WarSession
var _map: CorpsMap
var _desk: Desk
var _strip: OrderStrip
var _air: AirDesk
var _flights: Flights
## Where the fighters are in time, while the player chooses what they guard.
var _cover: AirCover
var _repairs := RepairList.new()
## Around what the player has chosen in the list of repairs.
var _marker: MarkedPlace
## One button for every corps on the front.
var _every_corps := HBoxContainer.new()
## How each division is, in a line or two.
var _divisions: VBoxContainer
var _army: Label
var _ask: Button
var _choices: HFlowContainer
var _name: Label
var _last: Label
var _told: Label
var _lines: GridContainer
var _tasks: Dictionary[String, Button] = {}
var _remove: Button
## Asks once more before a general is removed.
var _sure: VBoxContainer
var _prompt: Label
var _reports: VBoxContainer
var _chosen := -1
## The part of the border that the map was moved to last.
var _front := ""
var _picking := ""
var _shown := {}


func _ready() -> void:
	_desk = Desk.new(self)
	_strip = OrderStrip.new(_desk.top, _every_corps)
	_build_the_chosen(_desk.add_tab(Desk.ORDERS))
	_reports = _desk.add_tab(Desk.REPORTS)
	var air := _desk.add_tab(Desk.AIR)
	var overview := _desk.add_tab(Desk.OVERVIEW)
	_divisions = VBoxContainer.new()
	overview.add_child(_divisions)
	_repairs.chosen.connect(func(at: Vector2i) -> void: _marker.mark(at))
	Ui.section(overview, "Repairs").add_child(_repairs)
	Ui.section(overview, "Rules").add_child(Ui.paragraph(RULES, Desk.TEXT_WIDTH, &"QuietLabel"))
	var request := HBoxContainer.new()
	_ask = Ui.button("Ask the army for a division", func() -> void: _war.corps_asks_for_a_division())
	_ask.tooltip_text = "The General of the Army lends you a division of the army's reserve, or says why not."
	request.add_child(_ask)
	_army = Ui.paragraph("", 0.0, &"QuietLabel")
	_army.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_army.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	request.add_child(_army)
	_air = AirDesk.new(air, _desk.bottom, pick_for)
	_air.planned.connect(_show_the_cover)
	_desk.bottom.add_child(request)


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
	var other := Ui.section(stack, "Or send it somewhere")
	for task: Array in [[ATTACK, "Attack", "A"], [RELIEVE, "Take over a line", "R"], [WAIT, "Wait in reserve", "W"]]:
		var button := Ui.tagged(task[1], task[2], pick_for.bind(task[0]), &"TaggedChoice")
		button.toggle_mode = true
		_tasks[task[0]] = button
		other.add_child(button)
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
	_map = CorpsMap.new(walk, MAP)
	_map.can_be_moved = true
	_map.picked.connect(pick)
	_cover = AirCover.new(_map)
	_flights = Flights.new(_map.spot, _map.key)
	_map.add_child(_flights)
	_marker = MarkedPlace.new(_map)
	_prompt = _desk.show_map(_map)
	_desk.forget_the_news()
	_air.begin(war)
	var corps := war.corps()
	_chosen = corps.divisions[0].number
	_show_the_front(corps)
	pick_for("")
	show_war()


## Moves the map to the part of the border where the chosen division is, with everyone else who is there. Whoever
## has written nothing yet may be at any of their lines.
func _show_the_front(corps: Dictionary) -> void:
	_front = _front_of(corps, _chosen)
	var places := PackedVector2Array()
	for division: Dictionary in corps.divisions:
		if division.front == _front:
			for line: Dictionary in division.lines:
				if division.reports.is_empty() or line.name == division.reports[-1].line:
					places.append_array(line.course)
	_map.looks_at(places, get_viewport().get_visible_rect().size - Vector2(Desk.DOCK_WIDTH, Ui.BAR + AROUND_THE_MAP))


func _front_of(corps: Dictionary, number: int) -> String:
	for division: Dictionary in corps.divisions:
		if division.number == number:
			return division.front
	return ""


func show_war() -> void:
	var corps := _war.corps()
	_map.shows_the_corps(corps, _chosen)
	_map.shows_the_enemy(_war.enemy_units(), _war.unix_time())
	_flights.show_flights(_war.flights_in_the_air(), _war.ships_in_sight())
	_repairs.show_repairs(_war, corps.points)
	_desk.count_the_arrivals(Desk.AIR, _air.show_war(corps))
	_show_the_cover()
	if corps == _shown:
		return
	_shown = corps
	_show_the_army(corps)
	_offer_the_divisions(corps)
	_show_the_chosen()
	_show_every_division()


func _show_the_army(corps: Dictionary) -> void:
	_offer_every_corps(corps.every_corps)
	_strip.show_who_commands(corps, corps.army, "corps")
	_ask.disabled = corps.waits_for_an_answer
	_army.text = "%s has to answer your request." % corps.army.name if corps.waits_for_an_answer else WarText.army_answer(corps)
	_army.visible = _army.text != ""


func _offer_every_corps(every: Array) -> void:
	_clear(_every_corps)
	for one: Dictionary in every:
		var button := Ui.button(one.name, _take_corps.bind(one))
		button.toggle_mode = true
		button.set_pressed_no_signal(one.is_own)
		button.disabled = not one.is_own and not one.can_be_taken
		button.tooltip_text = "You lead it." if one.is_own else "Take over from %s." % WarText.commander(one.general)
		_every_corps.add_child(button)


func _take_corps(one: Dictionary) -> void:
	if one.is_own:
		# A click has let go of the button.
		_offer_every_corps(_shown.every_corps)
	else:
		takes_corps.emit(one.name)


func _offer_the_divisions(corps: Dictionary) -> void:
	_clear(_choices)
	for number: int in corps.divisions.size():
		var division: Dictionary = corps.divisions[number]
		var button := Ui.button(division.name, choose.bind(number), &"ChoiceButton")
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
	for number: int in division.lines.size():
		var line: Dictionary = division.lines[number]
		var button := Ui.tagged(line.name, Ui.key_in_a_row(number), _hold.bind(number))
		button.tooltip_text = WarText.which_line(line)
		_lines.add_child(button)
	Ui.share(_lines)
	for task in _tasks:
		_tasks[task].set_pressed_no_signal(task == _picking)
	_tasks[RELIEVE].disabled = _shown.divisions.size() < 2

## The last word of every division, and what all of them have written, the newest first.
func _show_every_division() -> void:
	_clear(_divisions)
	var all: Array[Dictionary] = []
	for division: Dictionary in _shown.divisions:
		for report: Dictionary in division.reports:
			all.append({"from": division.name, "report": report})
		_divisions.add_child(Ui.label(division.name, &"TitleLabel"))
		var last := WarText.of_a_division(division.reports[-1]) if division.reports else "No Report yet."
		_divisions.add_child(Ui.paragraph(last, Desk.TEXT_WIDTH, &"QuietLabel"))
	_desk.count_the_arrivals(Desk.REPORTS, all.map(func(one: Dictionary) -> int: return one.report.arrived_at))
	all.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.report.arrived_at > b.report.arrived_at)
	_clear(_reports)
	for one: Dictionary in all.slice(0, MOST_REPORTS):
		var written: int = one.report.written_at
		_reports.add_child(Ui.label("%s, %s at %s" % [one.from, WarText.date(written), WarText.clock(written)], &"SmallLabel"))
		_reports.add_child(Ui.paragraph(WarText.of_a_division(one.report), Desk.TEXT_WIDTH))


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
	_desk.show_tab(Desk.ORDERS)
	_chosen = _shown.divisions[number].number
	if _front_of(_shown, _chosen) != _front:
		_show_the_front(_shown)
	pick_for("")


func _show_the_cover() -> void:
	if _cover == null:
		return
	var at: Variant = _air.guards()
	if at != null or _picking == "interception":
		_cover.show_covers(_war, at)
	else:
		_cover.hide()


## The next click on the map is for this, or for nothing but choosing a division.
func pick_for(task: String) -> void:
	_picking = "" if task == _picking else task
	_desk.show_prompt(_picking != "")
	if _shown:
		if _picking:
			_prompt.text = AirDesk.PROMPTS[_picking] if _picking in AirDesk.PROMPTS else PROMPTS[_picking] % _division().name
		for mission in _air.buttons:
			_air.buttons[mission].set_pressed_no_signal(mission == _picking)
		_offer_the_divisions(_shown)
		_show_the_chosen()
	_show_the_cover()
	_ask_to_remove(false)


func pick(at: Vector2) -> void:
	var there := _map.division_at(at)
	match _picking:
		"" when there >= 0:
			_desk.show_tab(Desk.ORDERS)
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
		"airfield_attack":
			var airfield := _enemy_airfield_at(at)
			if airfield.is_empty():
				return
			_desk.show_tab(Desk.AIR)
			_air.plan_for(_picking, Vector2i(airfield.at))
		"ship_attack":
			var ship := _ship_at(at)
			if ship.is_empty():
				return
			_desk.show_tab(Desk.AIR)
			_air.plan_for(_picking, ship.goes_to)
		_ when _picking in AirDesk.KEYS:
			_desk.show_tab(Desk.AIR)
			_air.plan_for(_picking, _target_at(at))
	pick_for("")


## The Soviet airfield whose sign is close to where the player clicked.
func _enemy_airfield_at(at: Vector2) -> Dictionary:
	for landmark in IsthmusWalk.landmarks():
		if landmark.kind == "airfield" and landmark.side == "soviets" and Vector2(landmark.at).distance_to(at) <= CLOSE_ENOUGH * _map.metres:
			return landmark
	return {}


## The battleship whose sign is close to where the player clicked.
func _ship_at(at: Vector2) -> Dictionary:
	for ship in _war.ships_in_sight():
		if ship.at.distance_to(at) <= CLOSE_ENOUGH * _map.metres:
			return ship
	return {}


## A Strategic Point close to where the player clicked, or else a railway, or else the place itself.
func _target_at(at: Vector2) -> Vector2i:
	var point := _point_at(at)
	if point:
		return point.at
	var tracks := WarSession.track_at(Vector2i(at), CLOSE_ENOUGH * _map.metres)
	return tracks[0] if tracks else Vector2i(at)


## The same as a click on the button of this Air Mission.
func press_for_aircraft(mission: String) -> void:
	if not _air.buttons[mission].disabled:
		pick_for(mission)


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


## How far down the map begins.
func map_from() -> float:
	return _desk.map_from()
