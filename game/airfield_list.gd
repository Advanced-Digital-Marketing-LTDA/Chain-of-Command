class_name AirfieldList
extends VBoxContainer
## The Finnish airfields: whether aircraft can use them, what stands there and which guns protect them. A Corps
## General can move guns between them and the divisions.

var _war: WarSession
var _moves_guns: bool
var _fields := VBoxContainer.new()
var _guns := VBoxContainer.new()
var _shown := []
var _guns_shown := []


func _init(moves_guns: bool) -> void:
	_moves_guns = moves_guns
	add_child(_fields)
	add_child(_guns)


func show_airfields(war: WarSession) -> void:
	_war = war
	var fields := war.airfields()
	if fields != _shown:
		_shown = fields
		Ui.clear(_fields)
		for field in fields:
			_fields.add_child(Ui.paragraph(WarText.airfield(field), Desk.TEXT_WIDTH))
	if _moves_guns:
		_show_the_guns(fields)


func _show_the_guns(fields: Array[Dictionary]) -> void:
	var with_divisions := _war.corps_guns()
	var guns := [with_divisions, fields.map(func(field: Dictionary) -> Array: return field.guns)]
	if guns == _guns_shown:
		return
	_guns_shown = guns
	Ui.clear(_guns)
	_guns.add_child(Ui.label("Move anti-aircraft guns", &"SmallLabel"))
	var divisions: Dictionary[int, String] = {}
	for division: Dictionary in _war.corps().divisions:
		divisions[division.number] = division.name
	for its in with_divisions:
		var goes := func(to: Dictionary) -> void: _war.guns_go_to_an_airfield(its.division, its.number, to.airfield)
		_offer(its, its.name, _places(fields, divisions, -1).filter(func(to: Dictionary) -> bool: return "airfield" in to), goes)
	for field in fields:
		for number: int in field.guns.size():
			if not field.guns[number].is_there:
				continue
			var goes := func(to: Dictionary) -> void:
				if "airfield" in to:
					_war.guns_go_between_airfields(field.number, number, to.airfield)
				else:
					_war.guns_go_to_a_division(field.number, number, to.division)
			_offer(field.guns[number], field.name, _places(fields, divisions, field.number), goes)


## Everywhere that guns can go from this airfield.
func _places(fields: Array[Dictionary], divisions: Dictionary[int, String], from: int) -> Array[Dictionary]:
	var places: Array[Dictionary] = []
	for field in fields:
		if field.number != from:
			places.append({"airfield": field.number, "name": "%s airfield" % field.name})
	for division in divisions:
		places.append({"division": division, "name": divisions[division]})
	return places


func _offer(guns: Dictionary, where: String, places: Array[Dictionary], goes: Callable) -> void:
	var row := HBoxContainer.new()
	var what := Ui.label("%s, %s" % [WarText.air_guns(guns), where])
	what.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	what.clip_text = true
	what.tooltip_text = what.text
	what.mouse_filter = Control.MOUSE_FILTER_PASS
	row.add_child(what)
	var choice := OptionButton.new()
	choice.focus_mode = Control.FOCUS_NONE
	choice.add_item("Move to")
	for place in places:
		choice.add_item(place.name)
	choice.item_selected.connect(func(index: int) -> void:
		if index == 0:
			return
		# They leave within a minute. Then the list is made anew.
		choice.disabled = true
		goes.call(places[index - 1]))
	row.add_child(choice)
	_guns.add_child(row)
