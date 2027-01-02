class_name AirDesk
extends RefCounted
## What a Corps General knows and decides about aircraft. The tab shows how many are left, which divisions ask
## for some and where all of them are. The bar below the map sends them.

## The player has planned an Air Mission, or has thought better of it.
signal planned

## The buttons of each Air Mission, by their key.
const KEYS: Dictionary[String, String] = {"interdiction": "T", "airfield_attack": "F", "close_support": "G", "air_patrol": "V", "interception": "I", "reconnaissance": "L", "supply_drop": "S"}
const PROMPTS: Dictionary[String, String] = {
	"interdiction": "Click what the bombers should destroy behind the front: a depot, a station, a railway or a town. Esc cancels.",
	"airfield_attack": "Click the Soviet airfield that the bombers should attack. Esc cancels.",
	"close_support": "Click the troops that the bombers should hit. Esc cancels.",
	"air_patrol": "Click where the fighters should wait in the air for Soviet aircraft. Esc cancels.",
	"interception": "Click what the fighters should guard. They take off for every bomb target in the ring, and are there before the bombers inside the blue line. Esc cancels.",
	"reconnaissance": "Click where an aircraft should look for the enemy. Esc cancels.",
	"supply_drop": "Click the men who are cut off and need supplies. Esc cancels.",
}
const AUTOMATE := "Automate air missions"

## For each Air Mission, the button that waits for its place on the map.
var buttons: Dictionary[String, Button] = {}

var _war: WarSession
var _flying := Ui.paragraph("", Desk.TEXT_WIDTH)
var _tells := CheckBox.new()
var _planner := AirPlanner.new()
## The request that the planner is open for, or nothing if the corps sends them itself.
var _answers := {}
var _planned: VBoxContainer
var _points := []
## The minute that the flying weather is of.
var _minute := 0
var _fleets: VBoxContainer
var _abroad: VBoxContainer
## What was on its way from abroad when the list was made.
var _coming: Array = [null]
var _requests: VBoxContainer
var _flights: VBoxContainer
var _reports := AirReports.new()
var _airfields := AirfieldList.new(true)
var _stations := AirStations.new()
var _orders: VBoxContainer
## The last decision, where the player has just pressed a button.
var _last := Ui.paragraph("", 0.0, &"SmallLabel")
var _automate: Button
var _shown := {}


func _init(tab: VBoxContainer, bottom: VBoxContainer, pick_for: Callable) -> void:
	tab.add_child(_flying)
	_tells.text = "Tell me when it is good to fly"
	_tells.tooltip_text = "Once a day at most, as soon as it is light and the weather is good."
	_tells.focus_mode = Control.FOCUS_NONE
	_tells.toggled.connect(func(wants: bool) -> void: _war.hear_of_flying_weather(wants))
	tab.add_child(_tells)
	_planner.decided.connect(_send)
	_planner.closed.connect(planned.emit)
	tab.add_child(_planner)
	_requests = Ui.section(tab, "Divisions ask for")
	_planned = Ui.section(tab, "Planned")
	_flights = Ui.section(tab, "Air Missions now")
	Ui.section(tab, "Back from Air Missions").add_child(_reports)
	_fleets = Ui.section(tab, "Aircraft of the corps")
	_abroad = Ui.section(tab, "From abroad")
	Ui.section(tab, "Where they stand").add_child(_stations)
	Ui.section(tab, "Airfields").add_child(_airfields)
	_orders = Ui.section(tab, "Decided today")
	bottom.add_child(_last)
	var row := HFlowContainer.new()
	bottom.add_child(row)
	for mission in KEYS:
		var button := Ui.tagged("", KEYS[mission], pick_for.bind(mission), &"TaggedChoice")
		button.toggle_mode = true
		buttons[mission] = button
		row.add_child(button)
	_automate = make_the_automate_button(func() -> void: automate(_war))
	row.add_child(_automate)


## The same button for every general: the Staffs ask for aircraft and send them, whoever else is manual.
static func make_the_automate_button(action: Callable) -> Button:
	var button := Ui.tagged(AUTOMATE, "U", action)
	button.toggle_mode = true
	button.tooltip_text = "The Staffs of the divisions ask for aircraft, and the Staff of the corps sends them. Everything else stays as it is."
	return button


static func automate(war: WarSession) -> void:
	war.automate_the_air(not war.is_air_automatic())


func begin(war: WarSession) -> void:
	_war = war
	_shown = {}
	_coming = [null]
	_minute = 0
	_planner.close()


## The player says how this Air Mission is flown.
func plan_for(mission: String, at: Vector2i) -> void:
	_answers = {}
	_planner.open(_war, _war.usual_air_plan(mission, at), _points)


## What fighters that wait on the ground should guard, while the player plans it, or else nothing.
func guards() -> Variant:
	return _planner.plan.at if _planner.visible and _planner.plan.mission == "interception" else null


func _send(plan: Dictionary) -> void:
	if _answers:
		_war.corps_answers_for_aircraft(_answers.division, _answers.mission, plan)
	else:
		_war.corps_sends_aircraft(plan)


## When each request that waits for an answer was made, and when each Air Mission on the list ended.
func show_war(corps: Dictionary) -> Array:
	var air := _war.corps_air()
	_points = corps.points
	if WarText.minute(_war.unix_time()) != _minute:
		_minute = WarText.minute(_war.unix_time())
		_flying.text = WarText.flying_weather(_war.flying_weather(), _war.unix_time())
	_tells.set_pressed_no_signal(_war.hears_of_flying_weather())
	_planner.show_war()
	_automate.set_pressed_no_signal(_war.is_air_automatic())
	_airfields.show_airfields(_war)
	_stations.show_stations(_war)
	var coming := _war.aircraft_from_abroad()
	if coming != _coming:
		_coming = coming
		_clear(_abroad)
		AirOverview.list_the_deliveries(_abroad, coming)
	if air != _shown:
		_shown = air
		_show_the_requests(air.requests, corps.points)
		_show_what_is_planned(air.planned, corps.points)
		_show_the_flights(air, corps.points)
		_show_the_fleets(air.fleets)
		_show_the_orders(air.orders, corps.points)
		_reports.show_reports(air.reports, corps.points)
	var times: Array = air.requests.map(func(request: Dictionary) -> int: return request.asked_at)
	return times + air.reports.map(func(report: Dictionary) -> int: return report.ended_at)


func _show_the_requests(requests: Array, points: Array) -> void:
	_clear(_requests)
	if requests.is_empty():
		_requests.add_child(Ui.label("Nobody asks now.", &"QuietLabel"))
	for request: Dictionary in requests:
		_requests.add_child(Ui.paragraph(WarText.air_request(request, points), Desk.TEXT_WIDTH))
		var answers := HBoxContainer.new()
		answers.add_child(Ui.button("Send", _answer.bind(request, request.plan)))
		answers.add_child(Ui.button("Plan", _plan_an_answer.bind(request)))
		answers.add_child(Ui.button("Refuse", _answer.bind(request, {})))
		Ui.share(answers)
		_requests.add_child(answers)


func _answer(request: Dictionary, plan: Dictionary) -> void:
	_war.corps_answers_for_aircraft(request.division, request.mission, plan)
	if request == _answers:
		_planner.close()


func _plan_an_answer(request: Dictionary) -> void:
	_answers = request
	_planner.open(_war, request.plan, _points, request.name)


func _show_what_is_planned(all: Array, points: Array) -> void:
	_clear(_planned)
	for planned: Dictionary in all:
		_planned.add_child(Ui.paragraph(WarText.planned_mission(planned, points), Desk.TEXT_WIDTH))
		_planned.add_child(Ui.button("Call it off", func() -> void: _war.corps_calls_off_aircraft(planned.id)))
	if all.is_empty():
		_planned.add_child(Ui.label("Nothing.", &"QuietLabel"))


func _show_the_flights(air: Dictionary, points: Array) -> void:
	_clear(_flights)
	for sent: Dictionary in air.sent:
		_flights.add_child(Ui.paragraph("%s, %s: your Order goes out." % [WarText.AIR_MISSIONS[sent.mission], WarText.near(sent.at, points)], Desk.TEXT_WIDTH))
	for flight: Dictionary in air.flights:
		_flights.add_child(Ui.paragraph(WarText.air_mission(flight, points), Desk.TEXT_WIDTH))
	if air.sent.is_empty() and air.flights.is_empty():
		_flights.add_child(Ui.label("None.", &"QuietLabel"))


func _show_the_orders(orders: Array, points: Array) -> void:
	_clear(_orders)
	for order: Dictionary in orders:
		_orders.add_child(Ui.paragraph(WarText.air_order(order, points), Desk.TEXT_WIDTH, &"QuietLabel"))
	if orders.is_empty():
		_orders.add_child(Ui.label("Nothing yet.", &"QuietLabel"))
	_last.visible = not orders.is_empty()
	_last.text = WarText.air_order(orders[0], points) if orders else ""


func _show_the_fleets(fleets: Array) -> void:
	_clear(_fleets)
	_fleets.add_child(AirOverview.make_a_table(fleets))
	AirOverview.name_the_types(_fleets, fleets)
	for mission in buttons:
		var there := fleets.filter(func(fleet: Dictionary) -> bool: return fleet.aircraft == WarText.FLOWN_BY[mission])
		# A side that never had such aircraft in this War can't send any.
		buttons[mission].visible = not there.is_empty()
		buttons[mission].disabled = there.is_empty()
		if there.is_empty():
			continue
		var its: Dictionary = there[0]
		buttons[mission].text = WarText.aircraft_left(mission, its)
		# Whoever has flown today can still be planned for another day.
		buttons[mission].disabled = its.left == 0
		buttons[mission].tooltip_text = WarText.fleet(its)


func _clear(box: VBoxContainer) -> void:
	# A section keeps its line and its title.
	for old in box.get_children().slice(2):
		box.remove_child(old)
		old.queue_free()
