class_name GeneralScreen
extends CanvasLayer
## What the Branch General knows and decides. It never shows the truth, only Reports.

const SIDE_WIDTH := 520.0
const TOP_BAR := 60.0

var _war: WarSession
var _map: SituationMap
var _order: Label
var _reserve: Button
var _reports: VBoxContainer
var _reports_shown := -1


func _ready() -> void:
	Ui.background(self)

	var margin := MarginContainer.new()
	add_child(margin)
	margin.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	for side: String in ["left", "right", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, 20)
	margin.add_theme_constant_override("margin_top", int(TOP_BAR) + 20)
	var columns := HBoxContainer.new()
	columns.add_theme_constant_override("separation", 24)
	margin.add_child(columns)

	_map = SituationMap.new()
	_map.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	columns.add_child(_map)
	var side := VBoxContainer.new()
	side.custom_minimum_size.x = SIDE_WIDTH
	columns.add_child(side)

	side.add_child(Ui.label("Orders to the platoon", &"TitleLabel"))
	_order = Ui.paragraph("", SIDE_WIDTH, &"QuietLabel")
	side.add_child(_order)
	for task in WarText.TASKS:
		side.add_child(Ui.button(WarText.TASKS[task], _give_order.bind(task)))
	_reserve = Ui.button("Send the reserve squad", _send_reserve)
	side.add_child(_reserve)
	side.add_child(Ui.paragraph("An Order takes 5 to 20 minutes to arrive. The reserve takes 20 to 35, and you have only one. The platoon pulls back by itself once three in five men are lost.", SIDE_WIDTH, &"QuietLabel"))
	side.add_child(Ui.label("Reports", &"TitleLabel"))
	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	side.add_child(scroll)
	_reports = VBoxContainer.new()
	_reports.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(_reports)


func begin(war: WarSession) -> void:
	_war = war
	_reports_shown = -1


func show_war() -> void:
	var order := _war.last_order()
	_order.text = "Last sent at %s: %s." % [WarText.clock(order.written_at), WarText.TASKS[order.task]]
	var reserve := _war.reserve()
	_reserve.disabled = not reserve.is_empty()
	_reserve.text = "The reserve squad has been sent" if _reserve.disabled else "Send the reserve squad"
	var arrived := _war.reports().filter(func(report: Dictionary) -> bool: return report.has_arrived)
	arrived.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.arrives_at > b.arrives_at)
	var newest := {}
	for report: Dictionary in arrived:
		if newest.is_empty() or report.written_at > newest.written_at:
			newest = report
	_map.show_news(newest, _has_withdrawn(arrived), _reserve_news(reserve, arrived))
	if arrived.size() != _reports_shown:
		_reports_shown = arrived.size()
		_list(arrived)


func _has_withdrawn(arrived: Array) -> bool:
	return arrived.any(func(report: Dictionary) -> bool: return report.read_claim == "withdrawing")


func _reserve_news(reserve: Dictionary, arrived: Array) -> String:
	if reserve.is_empty():
		return ""
	for report: Dictionary in arrived:
		if report.read_claim == "reserve_arrived":
			return "Reserve squad arrived at %s" % WarText.clock(report.written_at)
	var times := [reserve.sent_at, reserve.due_from, reserve.due_by].map(WarText.clock)
	return "Reserve squad sent at %s, due between %s and %s" % times


func _list(arrived: Array) -> void:
	for old in _reports.get_children():
		_reports.remove_child(old)
		old.queue_free()
	if arrived.is_empty():
		_reports.add_child(Ui.label("None yet.", &"QuietLabel"))
	for report: Dictionary in arrived:
		var times := [WarText.clock(report.arrives_at), WarText.clock(report.written_at)]
		_reports.add_child(Ui.label("Arrived %s, written %s" % times, &"QuietLabel"))
		_reports.add_child(Ui.paragraph(WarText.news(report.read_claim, report.read_losses), SIDE_WIDTH - 20.0))


func _give_order(task: String) -> void:
	_war.give_order(task)


func _send_reserve() -> void:
	_war.send_reserve()
