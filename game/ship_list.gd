class_name ShipList
extends VBoxContainer
## The battleships off the coast: those in sight now, and how their last fights with the coastal fort ended.

const NEWEST := 5

var _shown := []


func show_ships(war: WarSession) -> void:
	var all := [war.ships_in_sight().map(WarText.ship_in_sight), war.sea_fights().slice(0, NEWEST).map(WarText.sea_fight)]
	if all == _shown:
		return
	_shown = all
	Ui.clear(self)
	for text: String in all[0]:
		add_child(Ui.paragraph(text, Desk.TEXT_WIDTH))
	if all[0].is_empty():
		add_child(Ui.label("None in sight.", &"QuietLabel"))
	for text: String in all[1]:
		add_child(Ui.paragraph(text, Desk.TEXT_WIDTH, &"QuietLabel"))
