class_name GeneralScreen
extends CanvasLayer
## What the Branch General knows and decides. It never shows the truth, only Reports.

const SIDE_WIDTH := 540.0
const TOP_BAR := 60.0
const RULES := "Click a company or press 1 to 6 to choose it. An Order takes the Staff 5 to 15 minutes, and a march 20 to 35. If no link works, a Runner takes 20 to 40 more. Two gaps in the line lose the sector, and so does one that stays open for two hours."

var _war: WarSession
var _map: SituationMap
var _relations: Label
var _name: Label
var _record: Label
var _orders: Label
var _staff: Label
var _tasks: Dictionary[String, Button] = {}
var _go_to: Array[Button] = []
var _guns: Array[Button] = []
var _engineers: Button
var _punish: Array[Button] = []
var _reports: VBoxContainer
var _reports_shown := -1
var _chosen := 0


func _ready() -> void:
	Ui.background(self)

	var margin := MarginContainer.new()
	add_child(margin)
	margin.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	for side: String in ["left", "right", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, 16)
	margin.add_theme_constant_override("margin_top", int(TOP_BAR) + 12)
	var columns := HBoxContainer.new()
	columns.add_theme_constant_override("separation", 20)
	margin.add_child(columns)

	_map = SituationMap.new()
	_map.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_map.unit_pressed.connect(choose)
	_map.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var left := VBoxContainer.new()
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.add_child(_map)
	_relations = Ui.paragraph("", 0.0)
	left.add_child(_relations)
	left.add_child(Ui.paragraph(RULES, 0.0, &"QuietLabel"))
	columns.add_child(left)
	var side := VBoxContainer.new()
	side.custom_minimum_size.x = SIDE_WIDTH
	columns.add_child(side)
	_build_unit(side)
	_build_guns(side)
	side.add_child(Ui.label("Reports", &"TitleLabel"))
	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	side.add_child(scroll)
	_reports = VBoxContainer.new()
	_reports.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(_reports)


func _build_unit(side: VBoxContainer) -> void:
	_name = Ui.label("", &"TitleLabel")
	side.add_child(_name)
	_record = Ui.paragraph("", SIDE_WIDTH, &"QuietLabel")
	side.add_child(_record)
	var tasks := HBoxContainer.new()
	for task: String in ["hold_until_dark", "hold_until_noon", "withdraw", "send_report"]:
		_tasks[task] = Ui.button(WarText.UNIT_TASKS[task], _give_order.bind(task))
		tasks.add_child(_tasks[task])
	side.add_child(tasks)
	var go_to := HBoxContainer.new()
	go_to.add_child(Ui.label("Send to:"))
	for stretch in WarText.STRETCHES.size():
		_go_to.append(Ui.button(WarText.STRETCHES[stretch], _send_there.bind(stretch)))
		_go_to[stretch].accessibility_name = "Send to: " + WarText.STRETCHES[stretch]
		go_to.add_child(_go_to[stretch])
	side.add_child(go_to)
	var others := HBoxContainer.new()
	_engineers = Ui.button("", _send_engineers)
	others.add_child(_engineers)
	_punish = [Ui.button("Remove commander", _remove_commander), Ui.button("Execute commander", _execute_commander)]
	for button in _punish:
		others.add_child(button)
	side.add_child(others)
	_orders = Ui.paragraph("", SIDE_WIDTH)
	side.add_child(_orders)
	_staff = Ui.paragraph("", SIDE_WIDTH, &"QuietLabel")
	side.add_child(_staff)


func _build_guns(side: VBoxContainer) -> void:
	var guns := HBoxContainer.new()
	guns.add_child(Ui.label("Guns fire for:"))
	for stretch in WarText.STRETCHES.size():
		var button := Ui.button(WarText.STRETCHES[stretch], _aim_guns.bind(stretch))
		button.toggle_mode = true
		button.accessibility_name = "Guns fire for: " + WarText.STRETCHES[stretch]
		_guns.append(button)
		guns.add_child(button)
	side.add_child(guns)


func begin(war: WarSession) -> void:
	_war = war
	_reports_shown = -1
	_chosen = 0


## Chooses the unit that the next Orders go to.
func choose(unit: int) -> void:
	_chosen = unit


func show_war() -> void:
	var units := _war.units()
	var arrived := _arrived(units.size())
	var tokens: Array[Dictionary] = []
	for unit in units.size():
		tokens.append(_token(unit, units[unit], arrived))
	var guns := _war.guns()
	_map.show_sector(tokens, guns, _chosen)
	_show_unit(units[_chosen])
	var turning_to: int = guns.next if guns.next >= 0 else guns.aimed_at
	for stretch in _guns.size():
		_guns[stretch].set_pressed_no_signal(stretch == turning_to)
	var relations := _war.relations()
	_relations.text = "Standing with the Supreme Commander: %d.  Trust of the commanders: %d.  Fear: %d." % [relations.standing, relations.trust, relations.fear]
	if arrived.size() != _reports_shown:
		_reports_shown = arrived.size()
		_list(arrived)


## Every Report that has arrived, newest first, with the unit it came from.
func _arrived(units: int) -> Array[Dictionary]:
	var arrived: Array[Dictionary] = []
	for unit in units:
		for report in _war.unit_reports(unit):
			if report.has_arrived:
				report.unit = unit
				arrived.append(report)
	arrived.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.arrives_at > b.arrives_at)
	return arrived


func _token(unit: int, known: Dictionary, arrived: Array[Dictionary]) -> Dictionary:
	var newest := {}
	for report in arrived:
		if report.unit == unit and (newest.is_empty() or report.written_at > newest.written_at):
			newest = report
	var token := {"believed_at": known.believed_at, "expected_at": known.expected_at, "news": "No Report yet", "written": ""}
	if newest:
		# Whoever was relieved wrote it when it still held the line.
		token.news = "Relieved" if known.believed_at < 0 and newest.read_claim in ["holding", "need_help", "need_engineers", "took_over"] else WarText.SHORT_CLAIMS[newest.read_claim]
		token.written = "%d lost, at %s" % [newest.read_losses, WarText.clock(newest.written_at)]
	return token


func _show_unit(unit: Dictionary) -> void:
	var where := "in reserve"
	if unit.believed_at >= 0:
		where = "at the %s" % WarText.STRETCHES[unit.believed_at].to_lower()
	_name.text = "%s, %s" % [WarText.UNITS[_chosen], where]
	var records: Array = WarText.SERVICE_RECORDS[_war.unit_temperament(_chosen)]
	_record.text = "Its commander: " + records[_war.unit_service_record(_chosen, records.size())]
	if unit.awaits_a_replacement:
		_record.text = "A new commander is on the way. It takes 20 to 35 minutes."
	for button in _punish:
		button.disabled = unit.awaits_a_replacement
	_engineers.disabled = unit.engineers_sent
	_engineers.text = "Engineers sent" if unit.engineers_sent else "Send two engineers"
	var orders := _war.unit_orders(_chosen)
	var noon: bool = Time.get_datetime_dict_from_unix_time(_war.unix_time()).hour >= 12
	_tasks["hold_until_noon"].disabled = noon
	_orders.text = _latest_orders(orders)
	_staff.text = _staff_order(unit, orders)


## The last two Orders, newest first, and how far each has come.
func _latest_orders(orders: Array[Dictionary]) -> String:
	var lines: PackedStringArray = []
	for index in range(orders.size() - 1, maxi(orders.size() - 3, 0), -1):
		var order := orders[index]
		var progress := "with the Staff"
		if order.is_overdue:
			progress = "Runner never came back"
		elif order.carrier:
			progress = "by %s at %s" % [WarText.CARRIERS[order.carrier], WarText.clock(order.leaves_at)]
		lines.append("%s  %s: %s." % [WarText.clock(order.written_at), WarText.unit_order(order), progress])
	return "\n".join(lines)


## What the Staff makes of the last Order for the platoons below.
func _staff_order(unit: Dictionary, orders: Array[Dictionary]) -> String:
	var stretch: int = unit.believed_at
	var last := orders[0]
	for order in orders:
		if order.task == "take_over":
			stretch = order.stretch
		if order.task != "send_report":
			last = order
	return "The Staff's Order to its three platoons: " + WarText.platoon_order(last.task, stretch)


func _list(arrived: Array[Dictionary]) -> void:
	for old in _reports.get_children():
		_reports.remove_child(old)
		old.queue_free()
	if arrived.is_empty():
		_reports.add_child(Ui.label("None yet.", &"QuietLabel"))
	for report in arrived:
		var facts := [WarText.UNITS[report.unit], WarText.clock(report.arrives_at), WarText.CARRIERS[report.carrier], WarText.clock(report.written_at)]
		_reports.add_child(Ui.label("%s, arrived %s by %s, written %s" % facts, &"QuietLabel"))
		_reports.add_child(Ui.paragraph(WarText.unit_news(report.read_claim, report.read_losses, report.stretch), SIDE_WIDTH - 20.0))
		if report.contradicts:
			_reports.add_child(Ui.label("An earlier Report gave higher losses.", &"QuietLabel"))


func _give_order(task: String) -> void:
	_war.order_unit(_chosen, task)


func _send_there(stretch: int) -> void:
	_war.send_unit(_chosen, stretch)


func _aim_guns(stretch: int) -> void:
	_war.aim_guns(stretch)


func _send_engineers() -> void:
	_war.send_unit_engineers(_chosen)


func _remove_commander() -> void:
	_war.remove_commander(_chosen)


func _execute_commander() -> void:
	_war.execute_commander(_chosen)
