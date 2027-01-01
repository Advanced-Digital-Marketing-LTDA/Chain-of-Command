class_name AirReports
extends VBoxContainer
## What came of the Air Missions that ended in the last day, the newest first. It shows a few, and all of them with
## a press of its button.

const NEWEST := 5

var _shown := []
var _points := []
var _shows_all := false


func show_reports(reports: Array, points: Array) -> void:
	if reports == _shown and get_child_count() > 0:
		return
	_shown = reports
	_points = points
	_list_them()


func _list_them() -> void:
	Ui.clear(self)
	if _shown.is_empty():
		add_child(Ui.label("None in the last day.", &"QuietLabel"))
	for report: Dictionary in _shown if _shows_all else _shown.slice(0, NEWEST):
		add_child(Ui.paragraph(WarText.air_report_title(report, _points), Desk.TEXT_WIDTH, &"SmallLabel"))
		add_child(Ui.paragraph(WarText.air_report(report), Desk.TEXT_WIDTH))
	if _shown.size() > NEWEST:
		add_child(Ui.button("Show fewer" if _shows_all else "Show all %d" % _shown.size(), _show_all_or_fewer))


func _show_all_or_fewer() -> void:
	_shows_all = not _shows_all
	_list_them()
