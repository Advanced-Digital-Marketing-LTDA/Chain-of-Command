class_name RepairList
extends VBoxContainer
## Everything broken under the player: what and where it is, who works on it and until when. A press shows the place.

signal chosen(at: Vector2i)

const NEWEST := 8
const TOOLTIP := "Press to see it on the map."

var _shown := []
var _shows_all := false


func show_repairs(war: WarSession, points: Array) -> void:
	var now := war.unix_time()
	var all := war.repairs().map(func(repair: Dictionary) -> Dictionary:
		return {"text": WarText.repair(repair, points, now), "at": repair.at})
	if all == _shown and get_child_count() > 0:
		return
	_shown = all
	_list_them()


func _list_them() -> void:
	Ui.clear(self)
	if _shown.is_empty():
		add_child(Ui.label("Nothing is broken.", &"QuietLabel"))
	for repair: Dictionary in _shown if _shows_all else _shown.slice(0, NEWEST):
		var button := Ui.button(repair.text, chosen.emit.bind(repair.at))
		button.alignment = HORIZONTAL_ALIGNMENT_LEFT
		button.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		button.custom_minimum_size.x = Desk.TEXT_WIDTH
		button.tooltip_text = TOOLTIP
		add_child(button)
	if _shown.size() > NEWEST:
		add_child(Ui.button("Show fewer" if _shows_all else "Show all %d" % _shown.size(), _show_all_or_fewer, &"TaggedChoice"))


func _show_all_or_fewer() -> void:
	_shows_all = not _shows_all
	_list_them()
