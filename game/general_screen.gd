class_name GeneralScreen
extends CanvasLayer
## What the Branch General knows and decides. It never shows the truth, only Reports.

const SIDE_WIDTH := 520.0
const TOP_BAR := 60.0

var _war: WarSession
var _map: SituationMap
var _record: Label
var _relations: Label
var _punish: HBoxContainer
var _orders: Label
var _reserve: Button
var _engineers: Button
var _until_noon: Button
var _reports: VBoxContainer
var _reports_shown := -1
## Whether the General has tried to punish a Platoon Leader who was dead.
var _already_fallen := false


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
	_record = Ui.paragraph("", SIDE_WIDTH, &"QuietLabel")
	side.add_child(_record)
	_relations = Ui.paragraph("", SIDE_WIDTH)
	side.add_child(_relations)
	_punish = HBoxContainer.new()
	_punish.add_child(Ui.button("Remove the Platoon Leader", _remove_leader))
	_punish.add_child(Ui.button("Have them executed", _execute_leader))
	side.add_child(_punish)
	for task in WarText.TASKS:
		var button := Ui.button(WarText.TASKS[task], _give_order.bind(task))
		if task == "hold_until_noon":
			_until_noon = button
		side.add_child(button)
	var help := HBoxContainer.new()
	_reserve = Ui.button("Send the reserve squad", _send_reserve)
	_engineers = Ui.button("Send two engineers", _send_engineers)
	help.add_child(_reserve)
	help.add_child(_engineers)
	side.add_child(help)
	side.add_child(Ui.paragraph("The Staff needs 5 to 15 minutes to pass an Order on. If no link works, a Runner takes 30 more, and he can be killed. The reserve and the engineers take 20 to 35, and each can go once.", SIDE_WIDTH, &"QuietLabel"))
	_orders = Ui.paragraph("", SIDE_WIDTH)
	side.add_child(_orders)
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
	_already_fallen = false


func show_war() -> void:
	_orders.text = _latest_orders()
	_show_leader()
	_until_noon.disabled = Time.get_datetime_dict_from_unix_time(_war.unix_time()).hour >= 12
	var reserve := _war.reserve()
	_reserve.disabled = not reserve.is_empty() or not _war.has_a_reserve()
	_reserve.text = "Send the reserve squad"
	if not reserve.is_empty():
		_reserve.text = "Reserve squad sent"
	elif not _war.has_a_reserve():
		_reserve.text = "Reserve given to others"
	_engineers.disabled = not _war.engineers().is_empty()
	_engineers.text = "Engineers sent" if _engineers.disabled else "Send two engineers"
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


func _show_leader() -> void:
	var records: Array = WarText.SERVICE_RECORDS[_war.temperament()]
	var waits := not _war.leader_can_be_punished() and not _war.leader_has_fallen()
	_record.text = "From the Platoon Leader's service record: " + records[_war.service_record(records.size())]
	if waits:
		_record.text = "A Replacement is on the way to the platoon. It takes 20 to 35 minutes."
	elif _already_fallen:
		_record.text = "The Platoon Leader had already fallen. The squads fight on without one."
	# Once the day is over, the summary of the day has these buttons.
	_punish.visible = not waits and not _already_fallen and not _war.ending()
	var relations := _war.relations()
	_relations.text = "Standing with the Supreme Commander: %d.  Trust of the Platoon Leader: %d.  Fear: %d." % [relations.standing, relations.trust, relations.fear]


## The last three Orders, newest first, and how far each has come.
func _latest_orders() -> String:
	var orders := _war.orders()
	orders.reverse()
	var lines: PackedStringArray = []
	for order: Dictionary in orders.slice(0, 3):
		var progress := "with the Staff"
		if order.is_overdue:
			progress = "Runner never came back"
		elif order.carrier:
			progress = "by %s at %s" % [WarText.CARRIERS[order.carrier], WarText.clock(order.leaves_at)]
		lines.append("%s  %s: %s." % [WarText.clock(order.written_at), WarText.SHORT_TASKS[order.task], progress])
	return "\n".join(lines)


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
		var facts := [WarText.clock(report.arrives_at), WarText.CARRIERS[report.carrier], WarText.clock(report.written_at)]
		_reports.add_child(Ui.label("Arrived %s by %s, written %s" % facts, &"QuietLabel"))
		_reports.add_child(Ui.paragraph(WarText.news(report.read_claim, report.read_losses), SIDE_WIDTH - 20.0))
		if report.contradicts:
			_reports.add_child(Ui.label("An earlier Report gave higher losses.", &"QuietLabel"))


func _give_order(task: String) -> void:
	_war.give_order(task)


func _remove_leader() -> void:
	_already_fallen = _war.leader_has_fallen()
	_war.remove_leader()


func _execute_leader() -> void:
	_already_fallen = _war.leader_has_fallen()
	_war.execute_leader()


func _send_reserve() -> void:
	_war.send_reserve()


func _send_engineers() -> void:
	_war.send_engineers()
