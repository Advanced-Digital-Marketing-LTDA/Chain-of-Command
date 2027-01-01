class_name AirOverview
extends RefCounted
## What a general who doesn't decide about aircraft knows of them: how many each corps has left, and who is on
## which Air Mission now.

## What is counted for each kind, by its title.
const COUNTS: Dictionary[String, String] = {"Left": "left", "In the air": "in_the_air", "Flights left": "can_fly", "Lost": "lost"}

var _tab: VBoxContainer
var _shown := []


func _init(tab: VBoxContainer) -> void:
	_tab = tab


## The names of the corps, and the Strategic Points that places are named by.
func show_war(war: WarSession, corps: Array, points: Array) -> void:
	var missions := war.air_missions()
	var fleets := corps.map(func(its: String) -> Array: return war.aircraft_of(its))
	var all := [corps, missions, fleets]
	if all == _shown:
		return
	_shown = all
	Ui.clear(_tab)
	for number in corps.size():
		var stack := Ui.section(_tab, corps[number])
		stack.add_child(make_a_table(fleets[number]))
		var its := missions.filter(func(mission: Dictionary) -> bool: return mission.corps == corps[number])
		for mission: Dictionary in its:
			stack.add_child(Ui.paragraph(WarText.air_mission(mission, points), Desk.TEXT_WIDTH))
		if its.is_empty():
			stack.add_child(Ui.label("No Air Missions now.", &"QuietLabel"))


static func make_a_table(fleets: Array) -> GridContainer:
	var table := GridContainer.new()
	table.columns = COUNTS.size() + 1
	table.add_theme_constant_override("h_separation", 16)
	for title: String in [""] + COUNTS.keys():
		table.add_child(Ui.label(title, &"SmallLabel"))
	for fleet: Dictionary in fleets:
		table.add_child(Ui.label(WarText.AIR_MISSIONS[fleet.mission]))
		for title in COUNTS:
			table.add_child(Ui.label(str(fleet[COUNTS[title]])))
	return table
