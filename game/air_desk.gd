class_name AirDesk
extends RefCounted
## What a Corps General knows and decides about aircraft. The tab shows how many are left, which divisions ask
## for some and where all of them are. The bar below the map sends them.

## The buttons of each Air Mission, by their key.
const KEYS: Dictionary[String, String] = {"strike": "T", "fighters": "V", "reconnaissance": "L"}
const PROMPTS: Dictionary[String, String] = {
	"strike": "Click what the bombers should hit: a station, a railway, a crossroads or any other place. Esc cancels.",
	"fighters": "Click where the fighters should wait for Soviet aircraft. Esc cancels.",
	"reconnaissance": "Click where an aircraft should look for the enemy. Esc cancels.",
}
const AUTOMATE := "Automate air missions"

## For each Air Mission, the button that waits for its place on the map.
var buttons: Dictionary[String, Button] = {}

var _war: WarSession
var _fleets := GridContainer.new()
var _requests: VBoxContainer
var _flights: VBoxContainer
var _orders: VBoxContainer
## The last decision, where the player has just pressed a button.
var _last := Ui.paragraph("", 0.0, &"SmallLabel")
var _automate: Button
var _shown := {}


func _init(tab: VBoxContainer, bottom: VBoxContainer, pick_for: Callable) -> void:
	_requests = Ui.section(tab, "Divisions ask for")
	_flights = Ui.section(tab, "Air Missions now")
	_fleets.columns = 5
	_fleets.add_theme_constant_override("h_separation", 16)
	Ui.section(tab, "Aircraft of the corps").add_child(_fleets)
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


## When each request that waits for an answer was made, the oldest first.
func show_war(corps: Dictionary) -> Array:
	var air := _war.corps_air()
	_automate.set_pressed_no_signal(_war.is_air_automatic())
	if air != _shown:
		_shown = air
		_show_the_requests(air.requests, corps.points)
		_show_the_flights(air, corps.points)
		_show_the_fleets(air.fleets)
		_show_the_orders(air.orders, corps.points)
	var times: Array = air.requests.map(func(request: Dictionary) -> int: return request.asked_at)
	times.sort()
	return times


func _show_the_requests(requests: Array, points: Array) -> void:
	_clear(_requests)
	if requests.is_empty():
		_requests.add_child(Ui.label("Nobody asks now.", &"QuietLabel"))
	for request: Dictionary in requests:
		_requests.add_child(Ui.paragraph(WarText.air_request(request, points), Desk.TEXT_WIDTH))
		var answers := HBoxContainer.new()
		answers.add_child(Ui.button("Send them", _answer.bind(request, true)))
		answers.add_child(Ui.button("Refuse", _answer.bind(request, false)))
		Ui.share(answers)
		_requests.add_child(answers)


func _answer(request: Dictionary, is_allowed: bool) -> void:
	_war.corps_answers_for_aircraft(request.division, request.mission, is_allowed)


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
	for title: String in ["", "Left", "In the air", "Flights left", "Lost"]:
		_fleets.add_child(Ui.label(title, &"SmallLabel"))
	for fleet: Dictionary in fleets:
		_fleets.add_child(Ui.label(WarText.AIR_MISSIONS[fleet.mission]))
		for what: String in ["left", "in_the_air", "can_fly", "lost"]:
			_fleets.add_child(Ui.label(str(fleet[what])))
		buttons[fleet.mission].text = WarText.aircraft_left(fleet)
		buttons[fleet.mission].disabled = not WarText.can_set_out(fleet)
		buttons[fleet.mission].tooltip_text = WarText.fleet(fleet)


func _clear(box: Container) -> void:
	# A section keeps its line and its title.
	for old in box.get_children().slice(2 if box is VBoxContainer else 0):
		box.remove_child(old)
		old.queue_free()
