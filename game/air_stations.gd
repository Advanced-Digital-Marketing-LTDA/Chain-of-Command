class_name AirStations
extends VBoxContainer
## Which airfield the aircraft of a corps fly from. Its general moves them to another one here.

var _war: WarSession
var _shown := []


func show_stations(war: WarSession) -> void:
	_war = war
	var stations := war.air_stations()
	if stations == _shown:
		return
	_shown = stations
	Ui.clear(self)
	if stations.is_empty():
		add_child(Ui.label("None.", &"QuietLabel"))
	for station in stations:
		add_child(Ui.paragraph(WarText.air_station(station), Desk.TEXT_WIDTH))
		if station.can_go_to:
			add_child(_make_the_choice(station))


func _make_the_choice(station: Dictionary) -> OptionButton:
	var choice := OptionButton.new()
	choice.focus_mode = Control.FOCUS_NONE
	choice.clip_text = true
	choice.add_item("Move them")
	for airfield: Dictionary in station.can_go_to:
		choice.add_item("To %s, takes %s" % [airfield.name, WarText.how_long(airfield.takes)])
	choice.item_selected.connect(func(index: int) -> void:
		if index == 0:
			return
		# They get the Order within a minute. Then the list is made anew.
		choice.disabled = true
		_war.corps_moves_aircraft(station.division, station.aircraft, station.can_go_to[index - 1].number))
	return choice
