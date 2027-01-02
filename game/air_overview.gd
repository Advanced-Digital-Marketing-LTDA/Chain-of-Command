class_name AirOverview
extends RefCounted
## What a general who doesn't decide about aircraft knows of them: how many each corps has left, and who is on
## which Air Mission now.

## What is counted for each kind, by its title.
const KINDS: Dictionary[String, String] = {"bombers": "Bombers", "fighters": "Fighters", "scouts": "Recon", "transports": "Transports"}
const COUNTS: Dictionary[String, String] = {"Left": "left", "In the air": "in_the_air", "Planned": "planned", "Flights left": "can_fly", "Lost": "lost"}

var _tab: VBoxContainer
var _shown := []
var _airfields := AirfieldList.new(false)
## What came of the Air Missions of each corps, by its name. They stay when everything else is made anew,
## as long as the corps is shown.
var _reports: Dictionary[String, AirReports] = {}


func _init(tab: VBoxContainer) -> void:
	_tab = tab


## The names of the corps, and the Strategic Points that places are named by. Returns when each Air Mission for the
## player's own division ended.
func show_war(war: WarSession, corps: Array, points: Array) -> Array:
	_airfields.show_airfields(war)
	var reports := war.air_reports()
	var own := reports.filter(func(report: Dictionary) -> bool: return report.is_for_the_player)
	var times := own.map(func(report: Dictionary) -> int: return report.ended_at)
	var missions := war.air_missions()
	var fleets := corps.map(func(its: String) -> Array: return war.aircraft_of(its))
	var coming := war.aircraft_from_abroad()
	var all := [corps, missions, fleets, reports, coming]
	if all == _shown:
		return times
	_shown = all
	for its: String in _reports.keys():
		if its in corps:
			_reports[its].get_parent().remove_child(_reports[its])
		else:
			# It goes with the rest of its corps.
			_reports.erase(its)
	if _airfields.get_parent() != null:
		_airfields.get_parent().remove_child(_airfields)
	Ui.clear(_tab)
	for number in corps.size():
		var stack := Ui.section(_tab, corps[number])
		stack.add_child(make_a_table(fleets[number]))
		name_the_types(stack, fleets[number])
		var its := missions.filter(func(mission: Dictionary) -> bool: return mission.corps == corps[number])
		for mission: Dictionary in its:
			stack.add_child(Ui.paragraph(WarText.air_mission(mission, points), Desk.TEXT_WIDTH))
		if its.is_empty():
			stack.add_child(Ui.label("No Air Missions now.", &"QuietLabel"))
		stack.add_child(Ui.label("Back from Air Missions", &"SmallLabel"))
		if corps[number] not in _reports:
			_reports[corps[number]] = AirReports.new()
		var list := _reports[corps[number]]
		stack.add_child(list)
		list.show_reports(reports.filter(func(report: Dictionary) -> bool: return report.corps == corps[number]), points)
	list_the_deliveries(Ui.section(_tab, "From abroad"), coming)
	Ui.section(_tab, "Airfields").add_child(_airfields)
	return times


static func make_a_table(fleets: Array) -> GridContainer:
	var table := GridContainer.new()
	table.columns = COUNTS.size() + 1
	table.add_theme_constant_override("h_separation", 12)
	for title: String in [""] + COUNTS.keys():
		table.add_child(Ui.label(title, &"SmallLabel"))
	for fleet: Dictionary in fleets:
		table.add_child(Ui.label(KINDS[fleet.aircraft]))
		for title in COUNTS:
			table.add_child(Ui.label(str(fleet[COUNTS[title]])))
	return table


## Which aircraft are left of each kind.
static func name_the_types(box: VBoxContainer, fleets: Array) -> void:
	for fleet: Dictionary in fleets:
		if fleet.types:
			box.add_child(Ui.paragraph("%s: %s" % [KINDS[fleet.aircraft], WarText.types(fleet.types)], Desk.TEXT_WIDTH, &"QuietLabel"))


## The aircraft that the whole country still gets from abroad.
static func list_the_deliveries(box: VBoxContainer, coming: Array) -> void:
	for its: Dictionary in coming:
		box.add_child(Ui.label(WarText.delivery(its)))
	if coming.is_empty():
		box.add_child(Ui.label("No more are coming.", &"QuietLabel"))
