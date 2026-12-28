class_name GeneralScreen
extends CanvasLayer
## What the Branch General knows and decides. It never shows the truth, only Reports.

signal surrendered

const SIDE_WIDTH := 500.0
const TOP_BAR := 60.0
const RULES := "Hold Summa and the Lähde road junction for five nights in a row to win, or take the Soviet guns and supply road. Ringed flags show who held these at midnight. The rest of the map comes from Reports, and fades as they get old. Infantry digs in after two hours in one place. A higher skill gets your Orders out faster."
const PLACE_TASKS: Array[String] = ["defend", "attack", "withdraw_to"]
const GUNS := "guns"
## What ends a Patrol, as far as Headquarters knows.
const PATROL_NEWS: Array[String] = ["patrol_saw", "patrol_saw_nobody", "patrol_raided", "patrol_missing", "no_men_for_a_patrol", "refuses_a_patrol"]
## A Patrol whose Report never came leaves the map after this long, in seconds.
const PATROL_SHOWN_FOR := 21600
const PROMPTS: Dictionary[String, String] = {
	"defend": "Choose where the %s should defend. Click, or use the arrow keys and Enter. Esc cancels.",
	"attack": "Choose where the %s should attack. Click, or use the arrow keys and Enter. Esc cancels.",
	"withdraw_to": "Choose where the %s should withdraw to. Click, or use the arrow keys and Enter. Esc cancels.",
	"patrol": "Choose where ten men of the %s should look for the enemy. Click, or use the arrow keys and Enter. Esc cancels.",
	GUNS: "Choose where the guns should fire. They hit anyone who is there. Click, or use the arrow keys and Enter. Esc cancels.",
}

var _war: WarSession
var _map: SituationMap
var _relations: Label
var _choices: Array[Button] = []
var _name: Label
var _record: Label
var _regard: Label
var _orders: Label
var _prompt: Label
## The buttons that need a place on the map, by task, and the guns.
var _place_buttons: Dictionary[String, Button] = {}
var _engineers: Button
var _radio: Button
var _strength: Label
var _punish: Array[Button] = []
var _surrender: Button
## Asks once more before the battle is given up.
var _sure: HBoxContainer
var _reports: VBoxContainer
var _reports_shown := -1
## Losses in the newest Report of each company.
## When each company last wrote that it refuses an Order.
var _refused_at: Array[float] = []
## When each company last wrote about a Patrol, or refused to send one.
var _patrolled_at: Array[float] = []
var _chosen := 0
## The task whose place is picked next on the map, or nothing.
var _picking := ""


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
	_map.place_pressed.connect(_pick)
	_map.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var left := VBoxContainer.new()
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.add_child(_map)
	_relations = Ui.paragraph("", 0.0)
	left.add_child(_relations)
	left.add_child(Ui.paragraph(RULES, 0.0, &"QuietLabel"))
	_build_surrender(left)
	columns.add_child(left)
	var side := VBoxContainer.new()
	side.custom_minimum_size.x = SIDE_WIDTH
	columns.add_child(side)
	_build_unit(side)
	side.add_child(Ui.label("Reports", &"TitleLabel"))
	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	side.add_child(scroll)
	_reports = VBoxContainer.new()
	_reports.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(_reports)


func _build_surrender(left: VBoxContainer) -> void:
	_surrender = Ui.button("Surrender", _ask_to_surrender.bind(true))
	_surrender.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	left.add_child(_surrender)
	_sure = HBoxContainer.new()
	_sure.add_child(Ui.label("The Soviets win the battle if you surrender."))
	_sure.add_child(Ui.button("Give up the battle", surrendered.emit))
	_sure.add_child(Ui.button("Fight on", _ask_to_surrender.bind(false)))
	left.add_child(_sure)


func _ask_to_surrender(asks: bool) -> void:
	_surrender.visible = not asks
	_sure.visible = asks


func _build_unit(side: VBoxContainer) -> void:
	var choices := HBoxContainer.new()
	for unit in WarText.UNITS.size():
		var choice := Ui.button("%d" % (unit + 1), choose.bind(unit))
		choice.accessibility_name = WarText.UNITS[unit]
		choice.toggle_mode = true
		choice.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		_choices.append(choice)
		choices.add_child(choice)
	side.add_child(choices)
	_name = Ui.label("", &"TitleLabel")
	side.add_child(_name)
	_record = Ui.paragraph("", SIDE_WIDTH, &"QuietLabel")
	side.add_child(_record)
	_strength = Ui.paragraph("", SIDE_WIDTH)
	side.add_child(_strength)
	_regard = Ui.paragraph("", SIDE_WIDTH)
	side.add_child(_regard)
	var tasks := HBoxContainer.new()
	for task in PLACE_TASKS:
		_add_place_button(tasks, task, WarText.UNIT_TASKS[task])
	side.add_child(tasks)
	var news := HBoxContainer.new()
	_add_place_button(news, "patrol", WarText.UNIT_TASKS["patrol"])
	news.add_child(Ui.button(WarText.UNIT_TASKS["send_report"], _demand_report))
	side.add_child(news)
	var support := HBoxContainer.new()
	_engineers = Ui.button("", _send_engineers)
	support.add_child(_engineers)
	_radio = Ui.button("", _send_radio)
	support.add_child(_radio)
	_add_place_button(support, GUNS, "")
	side.add_child(support)
	_punish = [Ui.button("Remove commander", _remove_commander), Ui.button("Execute commander", _execute_commander)]
	var punish := HBoxContainer.new()
	for button in _punish:
		punish.add_child(button)
	side.add_child(punish)
	_prompt = Ui.paragraph("", SIDE_WIDTH)
	_prompt.add_theme_color_override("font_color", SituationMap.CHOSEN)
	side.add_child(_prompt)
	_orders = Ui.paragraph("", SIDE_WIDTH)
	side.add_child(_orders)


func _add_place_button(row: HBoxContainer, task: String, text: String) -> void:
	var button := Ui.button(text, pick_a_place_for.bind(task))
	button.toggle_mode = true
	_place_buttons[task] = button
	row.add_child(button)


func begin(war: WarSession) -> void:
	_war = war
	_reports_shown = -1
	_chosen = 0
	pick_a_place_for("")
	_ask_to_surrender(false)


## Chooses the company that the next Orders go to.
func choose(unit: int) -> void:
	if unit < _war.units().size():
		_chosen = unit


## Waits for a place on the map. Nothing, or the same task again, stops waiting.
func pick_a_place_for(task: String) -> void:
	_picking = "" if task == _picking else task
	_map.picks_a_place = _picking != ""


func show_war() -> void:
	var units := _war.units()
	# Reports are read again only when a new one is in.
	var arrived := _war.arrived_reports()
	if arrived != _reports_shown:
		_reports_shown = arrived
		_read_reports(units.size())
	var marks: Array[Dictionary] = []
	for unit in units.size():
		marks.append(_mark(unit, units[unit]))
	var guns := _war.guns()
	_map.show_sector(marks, _war.known_enemies(), _war.strategic_points(), guns, _chosen, _war.unix_time())
	_show_unit(units)
	_show_guns(guns)
	var relations := _war.relations()
	_relations.text = "Standing with the Supreme Commander: %d.  Trust of the commanders: %d.  Fear: %d." % [relations.standing, relations.trust, relations.fear]
	var came := _war.arrived()
	if came:
		_relations.text += "\nCame at midnight: %d shells and %s." % [came.shells, WarText.men(came.men)]
	_relations.text += "\nYour skill as a General: %d%%.  " % _war.general_skill() + WarText.nights(_war.nights_held())
	var leaders := _war.leaders_skill()
	_relations.text += "\nSkill of the Platoon Leaders: ours %d%%, Soviet %d%%." % [leaders.x, leaders.y]
	_relations.text += "\n" + WarText.supply(_war.supply_points())


func _read_reports(units: int) -> void:
	var arrived: Array[Dictionary] = []
	_refused_at.clear()
	_patrolled_at.clear()
	for unit in units:
		var refused_at := -INF
		var patrolled_at := -INF
		for report in _war.unit_reports(unit):
			if report.has_arrived:
				report.unit = unit
				arrived.append(report)
				if report.read_claim == "refuses":
					refused_at = maxf(refused_at, report.written_at)
				if report.read_claim in PATROL_NEWS:
					patrolled_at = maxf(patrolled_at, report.written_at)
		_refused_at.append(refused_at)
		_patrolled_at.append(patrolled_at)
	arrived.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.arrives_at > b.arrives_at)
	_list(arrived)


## What the map shows of a company, with the way to where it was sent until it reports from there
## or refuses, and to where its Patrol goes until Headquarters hears of it.
func _mark(unit: int, known: Dictionary) -> Dictionary:
	var mark := {"platoons": known.platoons, "written_at": known.written_at, "men": known.men, "losses": known.losses}
	var with_a_place := _war.unit_orders(unit).filter(func(order: Dictionary) -> bool: return "to" in order)
	var orders := with_a_place.filter(func(order: Dictionary) -> bool: return order.task != "patrol")
	var patrols := with_a_place.filter(func(order: Dictionary) -> bool: return order.task == "patrol")
	if patrols and patrols.back().written_at > maxf(_patrolled_at[unit], _war.unix_time() - PATROL_SHOWN_FOR):
		mark.patrol = {"to": patrols.back().to, "written_at": patrols.back().written_at}
	if orders and orders.back().written_at > _refused_at[unit] and not _is_near(known.platoons, orders.back().to):
		mark.to = orders.back().to
	return mark


func _is_near(platoons: Array[Vector2i], place: Vector2i) -> bool:
	const NEAR := 450.0
	return platoons.any(func(platoon: Vector2i) -> bool: return Vector2(platoon).distance_to(place) < NEAR)


func _show_unit(units: Array[Dictionary]) -> void:
	var unit := units[_chosen]
	for index in _choices.size():
		_choices[index].visible = index < units.size()
		_choices[index].set_pressed_no_signal(index == _chosen)
	var platoons: Array[Vector2i] = unit.platoons
	var where := "nobody left"
	if platoons:
		where = WarText.where(platoons[platoons.size() / 2])
	_name.text = "%s, %s" % [WarText.UNITS[_chosen], where]
	var records: Array = WarText.SERVICE_RECORDS[_war.unit_temperament(_chosen)]
	_record.text = "Its commander: %s %s" % [records[_war.unit_service_record(_chosen, records.size())], WarText.STRENGTHS[_war.unit_strength(_chosen)]]
	_regard.text = "Standing with you: %d.  Trust in you: %d.  Fear of you: %d.  Fights of the company: %d." % [unit.standing, unit.trust, unit.fear, unit.fights]
	_strength.text = WarText.strength(unit)
	_regard.visible = not unit.awaits_a_replacement
	if unit.awaits_a_replacement:
		_record.text = "A new commander is on the way. It takes 20 to 35 minutes."
	for button in _punish:
		button.disabled = unit.awaits_a_replacement
	_engineers.disabled = unit.engineers_sent
	_engineers.text = "Engineers sent" if unit.engineers_sent else "Send engineers"
	_radio.visible = unit.radio_needs != ""
	if _radio.visible:
		_radio.text = WarText.RADIO_HELP[unit.radio_needs]
	_orders.text = _latest_orders(_war.unit_orders(_chosen))


func _show_guns(guns: Dictionary) -> void:
	var button := _place_buttons[GUNS]
	button.text = "Fire the guns, %d shells left" % guns.shells
	button.disabled = guns.shells < guns.shells_a_mission
	if button.disabled and _picking == GUNS:
		pick_a_place_for("")
	for task in _place_buttons:
		_place_buttons[task].set_pressed_no_signal(task == _picking)
	_prompt.visible = _picking != ""
	if _picking:
		var prompt := PROMPTS[_picking]
		_prompt.text = prompt if _picking == GUNS else prompt % WarText.UNITS[_chosen]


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
			if order.carrier == "runner":
				progress += ", due %s" % WarText.clock(order.due)
		var task := WarText.UNIT_TASKS[order.task]
		if "to" in order:
			task += ", %s" % WarText.where(order.to)
		lines.append("%s  %s: %s." % [WarText.clock(order.written_at), task, progress])
	return "\n".join(lines)


func _list(arrived: Array[Dictionary]) -> void:
	for old in _reports.get_children():
		_reports.remove_child(old)
		old.queue_free()
	if arrived.is_empty():
		_reports.add_child(Ui.label("None yet.", &"QuietLabel"))
	for report in arrived:
		var facts := [WarText.UNITS[report.unit], WarText.clock(report.written_at), WarText.CARRIERS[report.carrier], WarText.clock(report.arrives_at)]
		_reports.add_child(Ui.label("%s at %s, by %s, here at %s" % facts, &"QuietLabel"))
		_reports.add_child(Ui.paragraph(WarText.unit_news(report.read_claim, report.read_losses, report.read_enemies), SIDE_WIDTH - 30.0))
		if report.contradicts:
			_reports.add_child(Ui.label("An earlier Report gave higher losses.", &"QuietLabel"))


func _pick(place: Vector2i) -> void:
	if _picking == GUNS:
		_war.shell(place)
	else:
		_war.order_unit(_chosen, _picking, place)
	pick_a_place_for("")


func _demand_report() -> void:
	_war.demand_unit_report(_chosen)


func _send_radio() -> void:
	_war.send_unit_radio(_chosen)


func _send_engineers() -> void:
	_war.send_unit_engineers(_chosen)


func _remove_commander() -> void:
	_war.remove_commander(_chosen)


func _execute_commander() -> void:
	_war.execute_commander(_chosen)
