class_name GeneralScreen
extends CanvasLayer
## What the Branch General or a Division General knows and decides. It never shows the truth, only Reports.

signal surrendered
## The player wants to lead this platoon, or this squad of it, in person.
signal taken(post: String, platoon: Vector2i, squad: int)
## The player wants to be the general of another division.
signal goes_over(division: int)

const SIDE_WIDTH := 500.0
const TOP_BAR := 60.0
## Left free below the map for what the bottom of the screen tells about the whole front.
const BOTTOM_BAR := 44.0
const RULES := "Hold Summa and the Lähde road junction for five nights in a row to win, or take the Soviet guns and supply road. Ringed flags show who held these at midnight. The rest of the map comes from Reports, and fades as they get old. Infantry digs in after two hours in one place. A higher skill gets your Orders out faster. The mouse wheel zooms the map, and dragging with the right button moves it."
const RULES_OF_THE_ISTHMUS := "The generals above you order every evening which line to hold or what to attack. Obeying raises your Standing if it ends well. So does ignoring them if you turn out to be right, and it costs much more if you don't. Below 25 you lose your Post. Your division's front moves once most of its companies are at another line. Flags show who holds the Strategic Points, and the rest of the map comes from Reports. The mouse wheel zooms, and dragging with the right button moves the map."
const PLACE_TASKS: Array[String] = ["defend", "attack", "withdraw_to"]
## What the player chooses and gives Orders to, from the biggest to the smallest.
enum Level { REGIMENT, BATTALION, COMPANY, PLATOON }
const LEVELS: Array[String] = ["Regiment", "Battalions", "Companies", "Platoons"]
const LEVEL_SIGNS: Array[String] = ["III", "II", "I", "•••"]
const GUNS := "guns"
const FORT := "fort"
const BURN := "burn"
const BUNKER := "bunker"
## What the air force can be asked for.
const STRIKE := "strike"
const FIGHTERS := "fighters"
const SCOUTS := "reconnaissance"
## What the whole division does at a place, and not a unit of it.
const FOR_THE_DIVISION: Array[String] = [GUNS, FORT, BURN, BUNKER, STRIKE, FIGHTERS, SCOUTS]
## Squads in a platoon that hasn't been sent any more.
const SQUADS := 4
## The buttons for companies and platoons. No group has more of either.
const MOST_CHOICES := 15
## Metres that the map shows at least to each side of a division when it opens.
const MAP_REACHES := Vector2(9000.0, 7000.0)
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
	FORT: "Choose where the coastal fort should fire. It hits anyone who is there. Click, or use the arrow keys and Enter. Esc cancels.",
	BURN: "Choose the houses that your men should burn. The nearest platoon lights them if it is within 800 m. Click, or use the arrow keys and Enter. Esc cancels.",
	BUNKER: "Choose the trench where a concrete bunker should be built. It takes 146 days without a fight there. Click, or use the arrow keys and Enter. Esc cancels.",
	STRIKE: "Choose what the bombers should hit. Their bombs fall up to 300 m from there and hit anyone. Click, or use the arrow keys and Enter. Esc cancels.",
	FIGHTERS: "Choose where the fighters should wait for Soviet aircraft. Click, or use the arrow keys and Enter. Esc cancels.",
	SCOUTS: "Choose where an aircraft should look for the enemy. Click, or use the arrow keys and Enter. Esc cancels.",
}
## Why nothing can be done at the place that was picked.
const NOT_THERE: Dictionary[String, String] = {
	FORT: "No fort can fire there now. It has to be within reach, held by the Finns, and done with its last mission.",
	BUNKER: "Bunkers are built in the trenches of the map, where one is missing. Choose a place closer to one.",
}

var _war: WarSession
var _map: SituationMap
var _relations: Label
var _weather: Label
var _rules: Label
var _below: Control
var _divisions: HBoxContainer
var _division_buttons: HBoxContainer
var _generals: Label
## The last Order from above.
var _from_above: Label
var _groups: HBoxContainer
## What only those are for whom the general commands.
var _covers: Label
var _levels: Array[Button] = []
var _level := Level.COMPANY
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
## Who gets their supplies first, by priority.
var _priorities: Dictionary[String, Button] = {}
var _supply_row: HBoxContainer
var _surrender: Button
## Asks once more before the battle is given up.
var _sure: HBoxContainer
var _reports: VBoxContainer
var _reports_shown := -1
## When the Supply Report that is shown was written.
var _supply_shown := 0
## When each company last wrote that it refuses an Order.
var _refused_at: Array[float] = []
## When each company last wrote about a Patrol, or refused to send one.
var _patrolled_at: Array[float] = []
var _chosen := 0
## The chosen platoon of that company.
var _platoon := 0
## The company and the platoon that each mark on the map stands for.
var _marked: Array[Vector2i] = []
## The buttons that only a single company is for.
var _for_a_company: Array[Control] = []
## The buttons that lead the chosen platoon, and then each of its squads.
var _lead: Array[Button] = []
var _leads: VBoxContainer
## The task whose place is picked next on the map, or nothing.
var _picking := ""
## Whether the last place that was picked for it was a wrong one.
var _is_not_there := false
var _relief: Button
## What the air force has answered last.
var _air: Label
var _for_the_isthmus: Array[Control] = []
## The minute of the war whose fieldworks are on the map.
var _works_of := -1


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
	_map.mark_pressed.connect(_choose_mark)
	_map.place_pressed.connect(_pick)
	_map.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var left := VBoxContainer.new()
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_build_divisions(left)
	left.add_child(_map)
	_weather = Ui.paragraph("", 0.0)
	left.add_child(_weather)
	_relations = Ui.paragraph("", 0.0)
	left.add_child(_relations)
	_rules = Ui.paragraph("", 0.0, &"QuietLabel")
	left.add_child(_rules)
	_build_surrender(left)
	_below = Control.new()
	_below.custom_minimum_size.y = BOTTOM_BAR
	left.add_child(_below)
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


## A button for each division, and the generals of both sides at the chosen one.
func _build_divisions(left: VBoxContainer) -> void:
	_divisions = HBoxContainer.new()
	_divisions.add_child(Ui.label("Division"))
	_division_buttons = HBoxContainer.new()
	_divisions.add_child(_division_buttons)
	var rules := Ui.button("Rules", func() -> void: _rules.visible = not _rules.visible)
	rules.tooltip_text = "Shows or hides how the generals above you judge you."
	_divisions.add_child(rules)
	left.add_child(_divisions)
	_generals = Ui.paragraph("", 0.0)
	left.add_child(_generals)
	_from_above = Ui.paragraph("", 0.0)
	left.add_child(_from_above)


## Divisions come during the war, and get other names and generals.
func name_the_generals() -> void:
	for old in _division_buttons.get_children():
		_division_buttons.remove_child(old)
		old.queue_free()
	var all := _war.divisions_now()
	for number in all.size():
		var division := all[number]
		var button := Ui.button(division.name.trim_suffix(" Division"), goes_over.emit.bind(number))
		button.toggle_mode = true
		button.tooltip_text = "Take over from %s." % WarText.commander(division.general)
		_division_buttons.add_child(button)
	if WarText.is_the_isthmus:
		_generals.text = _who_leads(_war.own_forces())
	_offer_the_groups()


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
	var levels := HBoxContainer.new()
	for level in LEVELS.size():
		var button := Ui.button(LEVELS[level], show_level.bind(level))
		button.toggle_mode = true
		button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		_levels.append(button)
		levels.add_child(button)
	side.add_child(levels)
	_groups = HBoxContainer.new()
	side.add_child(_groups)
	var choices := HFlowContainer.new()
	for number in MOST_CHOICES:
		var choice := Ui.button("%d" % (number + 1), choose.bind(number))
		choice.toggle_mode = true
		choice.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		_choices.append(choice)
		choices.add_child(choice)
	side.add_child(choices)
	_name = Ui.paragraph("", SIDE_WIDTH, &"TitleLabel")
	side.add_child(_name)
	_record = Ui.paragraph("", SIDE_WIDTH, &"QuietLabel")
	side.add_child(_record)
	_strength = Ui.paragraph("", SIDE_WIDTH)
	side.add_child(_strength)
	_regard = Ui.paragraph("", SIDE_WIDTH)
	side.add_child(_regard)
	_covers = Ui.paragraph("It delays the Soviets from line to line, until you order it somewhere else.", SIDE_WIDTH)
	side.add_child(_covers)
	var tasks := HBoxContainer.new()
	for task in PLACE_TASKS:
		_add_place_button(tasks, task, WarText.UNIT_TASKS[task])
	side.add_child(tasks)
	var news := HBoxContainer.new()
	_add_place_button(news, "patrol", WarText.UNIT_TASKS["patrol"])
	news.add_child(Ui.button(WarText.UNIT_TASKS["send_report"], _demand_report))
	side.add_child(news)
	_for_a_company.append(_place_buttons["patrol"])
	var support := HBoxContainer.new()
	_engineers = Ui.button("", _send_engineers)
	support.add_child(_engineers)
	_radio = Ui.button("", _send_radio)
	support.add_child(_radio)
	_add_place_button(support, GUNS, "")
	side.add_child(support)
	var defenses := HBoxContainer.new()
	_add_place_button(defenses, FORT, "")
	_add_place_button(defenses, BURN, "Burn a village")
	_add_place_button(defenses, BUNKER, "Build a bunker")
	side.add_child(defenses)
	_relief = Ui.button("", func() -> void: _war.ask_for_relief())
	side.add_child(_relief)
	var air := HBoxContainer.new()
	air.add_child(Ui.label("Aircraft:"))
	for mission: String in WarText.AIR_MISSIONS:
		_add_place_button(air, mission, WarText.AIR_MISSIONS[mission])
	side.add_child(air)
	_air = Ui.paragraph("", SIDE_WIDTH, &"QuietLabel")
	side.add_child(_air)
	_for_the_isthmus = [defenses, _relief, air, _air]
	_supply_row = HBoxContainer.new()
	for priority in WarText.PRIORITIES:
		var button := Ui.button(WarText.PRIORITIES[priority], _prioritise.bind(priority))
		button.toggle_mode = true
		_priorities[priority] = button
		_supply_row.add_child(button)
	side.add_child(_supply_row)
	_punish = [Ui.button("Remove commander", _remove_commander), Ui.button("Execute commander", _execute_commander)]
	var punish := HBoxContainer.new()
	for button in _punish:
		punish.add_child(button)
	side.add_child(punish)
	_for_a_company.append_array([_record, _regard, _engineers, _radio, punish])
	_leads = VBoxContainer.new()
	var as_leader := HBoxContainer.new()
	_offer(as_leader, "Lead this platoon", "platoon_leader", 0)
	for squad in SQUADS:
		_offer(as_leader, "Squad %d" % (squad + 1), "squad_leader", squad)
	_leads.add_child(as_leader)
	var as_soldier := HBoxContainer.new()
	as_soldier.add_child(Ui.label("Be a soldier in"))
	for squad in SQUADS:
		_offer(as_soldier, "Squad %d" % (squad + 1), "soldier", squad)
	_leads.add_child(as_soldier)
	side.add_child(_leads)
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


func begin(war: WarSession, walk: IsthmusWalk) -> void:
	_war = war
	_reports_shown = -1
	_chosen = 0
	_map.begin(walk)
	_rules.text = RULES_OF_THE_ISTHMUS if WarText.is_the_isthmus else RULES
	_rules.visible = not WarText.is_the_isthmus
	_below.visible = WarText.is_the_isthmus
	_divisions.visible = WarText.is_the_isthmus
	_generals.visible = WarText.is_the_isthmus
	_from_above.visible = WarText.is_the_isthmus
	for control in _for_the_isthmus:
		control.visible = WarText.is_the_isthmus
	_works_of = -1
	name_the_generals()
	if WarText.is_the_isthmus:
		var places: Array[Vector2] = []
		for unit in war.units():
			for platoon: Vector2i in unit.platoons:
				places.append(platoon)
		_map.show_all_of(places, MAP_REACHES)
	show_level(Level.COMPANY)
	_ask_to_surrender(false)


## The generals of both sides, by name.
func _who_leads(forces: Dictionary) -> String:
	var lines: PackedStringArray = ["You are %s." % WarText.commander(forces.general)]
	for side: Array in [["Above you", forces.above], ["Against you", forces.soviets]]:
		if side[1]:
			lines.append("%s: %s." % [side[0], "; ".join(side[1].map(WarText.commander))])
	return "\n".join(lines)


## A button for each regiment, and one for the group that covers the main line.
func _offer_the_groups() -> void:
	for old in _groups.get_children():
		_groups.remove_child(old)
		old.queue_free()
	var groups := WarText.groups()
	_groups.visible = groups.size() > 1
	for group in groups.size():
		var button := Ui.button(groups[group].trim_prefix("Infantry Regiment ").trim_prefix("Group "), _choose_group.bind(group))
		button.toggle_mode = true
		button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		_groups.add_child(button)


func _choose_group(group: int) -> void:
	_choose_company(WarText.companies_of(group)[0])
	if _picking not in FOR_THE_DIVISION + [""]:
		pick_a_place_for("")


## The group that covers the main line has no battalions.
func _choose_company(unit: int) -> void:
	_chosen = unit
	if _level == Level.BATTALION and _covers_the_main_line():
		_level = Level.REGIMENT


func _group() -> int:
	return WarText.group_of(_chosen)


## Whether whoever is chosen belongs to the group that covers the main line.
func _covers_the_main_line() -> bool:
	return _chosen >= WarText.commanded


## Chooses among regiments, battalions, companies or platoons from now on.
func show_level(level: Level) -> void:
	_level = level
	if level == Level.BATTALION and _covers_the_main_line():
		_chosen = 0
	pick_a_place_for("")


## Chooses the battalion, the company or the platoon that the next Orders go to, by its number.
func choose(number: int) -> void:
	var its := WarText.companies_of(_group())
	match _level:
		Level.REGIMENT when number < WarText.groups().size():
			_choose_group(number)
		Level.BATTALION when number < WarText.BATTALIONS.size():
			_chosen = its[number * WarSession.battalion_size()]
		Level.COMPANY when number < its.size():
			_chosen = its[number]
		Level.PLATOON when number in _platoons_left():
			_platoon = number
	if _picking not in FOR_THE_DIVISION + [""]:
		pick_a_place_for("")


func _choose_mark(mark: int) -> void:
	_choose_company(_marked[mark].x)
	_platoon = _marked[mark].y


func _platoons_left() -> PackedInt32Array:
	return _war.units()[_chosen].platoon_numbers


## The companies that belong to whatever is chosen.
func _companies() -> Array:
	var size := WarSession.battalion_size()
	match _level:
		Level.REGIMENT:
			return WarText.companies_of(_group())
		Level.BATTALION:
			return range(_chosen / size * size, (_chosen / size + 1) * size)
	return [_chosen]


## What the Orders go to, in words.
func _name_of_the_chosen() -> String:
	match _level:
		Level.REGIMENT:
			return WarText.groups()[_group()]
		Level.BATTALION:
			return _battalion(_chosen / WarSession.battalion_size())
		Level.PLATOON:
			return "%s of the %s" % [WarText.PLATOONS[_platoon], WarText.units[_chosen]]
	return WarText.units[_chosen]


## A battalion by its number in the division, such as "2nd Battalion of Infantry Regiment 11".
func _battalion(number: int) -> String:
	var its_name := WarText.BATTALIONS[number % WarText.BATTALIONS.size()]
	if WarText.regiments.size() == 1:
		return its_name
	return "%s of %s" % [its_name, WarText.regiments[number / WarText.BATTALIONS.size()]]


## A button that makes the player this, in the chosen platoon.
func _offer(row: HBoxContainer, its_name: String, post: String, squad: int) -> void:
	var button := Ui.button(its_name, _take.bind(post, squad))
	button.set_meta("post", post)
	button.set_meta("squad", squad)
	row.add_child(button)
	_lead.append(button)


func _take(post: String, squad: int) -> void:
	taken.emit(post, Vector2i(_chosen, _platoon), squad)


## The same as a click on the button for this task, if there is one now.
func press(task: String) -> void:
	if _place_buttons[task].is_visible_in_tree():
		pick_a_place_for(task)


func press_for_relief() -> void:
	if _relief.is_visible_in_tree() and not _relief.disabled:
		_war.ask_for_relief()


## Waits for a place on the map. Nothing, or the same task again, stops waiting.
func pick_a_place_for(task: String) -> void:
	_picking = "" if task == _picking else task
	_is_not_there = false
	_map.picks_a_place = _picking != ""


func show_war() -> void:
	var units := _war.units()
	# Reports are read again only when a new one is in.
	var arrived := _war.arrived_reports()
	var supply: Dictionary = _war.supply_report()
	if arrived != _reports_shown or supply.get("written_at", 0) != _supply_shown:
		_reports_shown = arrived
		_supply_shown = supply.get("written_at", 0)
		_read_reports(units.size())
	var guns := _war.guns()
	_map.show_cut_roads(_war.cut_roads())
	_map.show_sector(_marks(units), _war.known_enemies(), _war.strategic_points(), guns, _war.unix_time())
	_map.show_tank_guns(_war.known_tank_guns())
	if WarText.is_the_isthmus:
		_map.show_lines(_war.lines())
		_show_the_order_from_above()
		_show_the_defenses()
	_show_unit(units)
	_show_guns(guns)
	_weather.text = WarText.forecast(_war.forecast())
	if WarText.is_the_isthmus:
		_weather.text += "\n" + WarText.ice(_war.ice())
	var relations := _war.relations()
	_relations.text = "Standing with %s: %d.  Trust of the commanders: %d.  Fear: %d." % [WarText.superior(), relations.standing, relations.trust, relations.fear]
	var came := _war.arrived()
	if came:
		_relations.text += "\nCame to the depots at midnight: %d shells and %s." % [came.shells, WarText.men(came.men)]
	if not WarText.is_the_isthmus:
		_relations.text += "\nYour skill as a General: %d%%.  " % _war.general_skill() + WarText.nights(_war.nights_held())
	var leaders := _war.leaders_skill()
	_relations.text += "\nSkill of the Platoon Leaders: ours %d%%, Soviet %d%%." % [leaders.x, leaders.y]
	if not WarText.is_the_isthmus:
		_relations.text += "\n" + WarText.supply(_war.supply_points())
	for station in _war.supply_station():
		_relations.text += "\nYour supplies come in %s." % WarText.where(station)


func _show_the_defenses() -> void:
	var forts := _war.forts()
	var minute := _war.unix_time() / 60
	if minute != _works_of:
		_works_of = minute
		_map.show_fieldworks(_war.fieldworks(), forts)
	var fort := _place_buttons[FORT]
	fort.visible = not forts.is_empty()
	fort.text = "Ask the fort for fire, %d shells left" % forts.reduce(func(all: int, one: Dictionary) -> int: return all + one.shells, 0)
	if not fort.visible and _picking == FORT:
		pick_a_place_for("")
	var answers := _war.air_answers()
	_air.text = WarText.air_answer(answers[-1]) if answers else ""
	_map.show_the_air(answers.filter(func(answer: Dictionary) -> bool: return answer.refusal == "" and answer.arrives_at > _war.unix_time()), _war.anti_aircraft_guns())
	var relief := _war.relief()
	_relief.visible = relief.is_broken or relief.is_asked_for
	_relief.disabled = relief.is_asked_for
	_relief.text = "You have asked to be pulled out" if relief.is_asked_for else "Ask to pull the broken division out"


func _show_the_order_from_above() -> void:
	var order := _war.order_from_above()
	if order.is_empty():
		_from_above.text = "No Orders from above yet."
		return
	_from_above.text = "Order from %s, written at %s, here at %s: %s" % [order.from, WarText.clock(order.written_at), WarText.clock(order.arrived_at), WarText.from_above(order)]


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


## What the map shows at this level.
func _marks(units: Array[Dictionary]) -> Array[Dictionary]:
	var companies: Array[Dictionary] = []
	for unit in units.size():
		companies.append(_company(unit, units[unit]))
	_marked.clear()
	var marks: Array[Dictionary] = []
	match _level:
		Level.REGIMENT:
			var groups := WarText.groups()
			for group in groups.size():
				var its := WarText.companies_of(group)
				var its_companies := companies.slice(its[0], its[-1] + 1)
				marks.append(_together(its_companies, groups[group], groups[group].get_slice(" ", groups[group].get_slice_count(" ") - 1)))
				_marked.append(Vector2i(its[0], _platoon))
		Level.BATTALION:
			var size := WarSession.battalion_size()
			for battalion in WarText.commanded / size:
				var its := companies.slice(battalion * size, (battalion + 1) * size)
				marks.append(_together(its, _battalion(battalion), WarText.ROMAN[battalion % WarText.ROMAN.size()]))
				_marked.append(Vector2i(battalion * size, 0))
		Level.COMPANY:
			marks = companies
			for unit in units.size():
				_marked.append(Vector2i(unit, 0))
		Level.PLATOON:
			for unit in units.size():
				for index: int in units[unit].platoons.size():
					var number: int = units[unit].platoon_numbers[index]
					marks.append(_one_platoon(unit, companies[unit], index, number))
					_marked.append(Vector2i(unit, number))
	for mark in marks.size():
		var is_its_platoon := _level != Level.PLATOON or _marked[mark].y == _platoon
		marks[mark].chosen = _marked[mark].x in _companies() and is_its_platoon
		marks[mark].size = LEVEL_SIGNS[_level]
	return marks


## A company with the way to where it was sent until it reports from there or refuses, and to where its
## Patrol goes until Headquarters hears of it.
func _company(unit: int, known: Dictionary) -> Dictionary:
	var mark := SituationMap.company(unit, known)
	mark.merge({"men": known.men, "losses": known.losses, "ways": []})
	var with_a_place := _war.unit_orders(unit).filter(func(order: Dictionary) -> bool: return "to" in order)
	var orders := with_a_place.filter(func(order: Dictionary) -> bool: return order.task in PLACE_TASKS)
	var patrols := with_a_place.filter(func(order: Dictionary) -> bool: return order.task == "patrol")
	if patrols and patrols.back().written_at > maxf(_patrolled_at[unit], _war.unix_time() - PATROL_SHOWN_FOR):
		mark.patrol = {"to": patrols.back().to, "written_at": patrols.back().written_at}
	if orders and orders.back().written_at > _refused_at[unit] and known.platoons and not _is_near(known.platoons, orders.back().to):
		mark.ways.append([known.platoons[known.platoons.size() / 2], orders.back().to])
	return mark


## Several companies as one, as old as the oldest news of them.
func _together(companies: Array[Dictionary], its_name: String, label: String) -> Dictionary:
	var all := {"name": its_name, "label": label, "men": 0, "losses": 0, "platoons": [] as Array[Vector2i], "labels": [] as Array[String], "ways": [], "written_at": companies[0].written_at, "located_at": PackedInt64Array(), "seen_at": 0}
	for company in companies:
		all.men += company.men
		all.losses += company.losses
		for part: String in ["platoons", "labels", "ways", "located_at"]:
			all[part].append_array(company[part])
		all.written_at = mini(all.written_at, company.written_at)
		all.seen_at = maxi(all.seen_at, company.seen_at)
	return all


## One platoon, with the way to where it was sent by itself, until its company goes somewhere else.
func _one_platoon(unit: int, company: Dictionary, index: int, number: int) -> Dictionary:
	var at: Vector2i = company.platoons[index]
	var mark := {
		"name": "%s of the %s" % [WarText.PLATOONS[number], company.name], "label": company.labels[index],
		"platoons": [at] as Array[Vector2i], "labels": [company.labels[index]] as Array[String], "written_at": company.written_at, "located_at": PackedInt64Array([company.located_at[index]]), "ways": [],
	}
	for order in _war.unit_orders(unit):
		if order.task in PLACE_TASKS:
			mark.ways.clear()
		elif order.get("platoon", -1) == number and not _is_near([at], order.to):
			mark.ways = [[at, order.to]]
	return mark


func _is_near(platoons: Array, place: Vector2i) -> bool:
	const NEAR := 450.0
	return platoons.any(func(platoon: Vector2i) -> bool: return Vector2(platoon).distance_to(place) < NEAR)


func _show_unit(units: Array[Dictionary]) -> void:
	_show_choices()
	var unit := units[_chosen]
	for control in _for_a_company:
		control.visible = _level == Level.COMPANY
	_leads.visible = _level == Level.PLATOON
	_supply_row.visible = _level != Level.PLATOON
	for priority in _priorities:
		var has_it := func(company: int) -> bool: return units[company].priority == priority
		_priorities[priority].set_pressed_no_signal(_companies().all(has_it))
	for button in _lead:
		button.disabled = not _war.can_take(button.get_meta("post"), Vector2i(_chosen, _platoon), button.get_meta("squad"))
	_place_buttons["withdraw_to"].visible = _level != Level.PLATOON
	_place_buttons["defend"].text = WarText.UNIT_TASKS["send_platoon" if _level == Level.PLATOON else "defend"]
	var platoons: Array[Vector2i] = unit.platoons
	_covers.visible = _companies().any(func(company: int) -> bool: return units[company].covers)
	if _level != Level.COMPANY:
		_show_more_or_less(units)
		return
	var where := "nobody left"
	if platoons:
		where = WarText.where(platoons[platoons.size() / 2])
	_name.text = "%s, %s" % [WarText.units[_chosen], where]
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
	_orders.text = _latest_orders(_since_dawn(_chosen))


## The regiment, a battalion or a single platoon.
func _show_more_or_less(units: Array[Dictionary]) -> void:
	_name.text = _name_of_the_chosen()
	if _level == Level.PLATOON:
		var index := _platoons_left().find(_platoon)
		var place := WarText.where(units[_chosen].platoons[index]) if index >= 0 else "nobody left"
		_strength.text = "It is %s. Its company passes your Order on, and the other platoons stay." % place
		_orders.text = _latest_orders(_war.unit_orders(_chosen).filter(func(order: Dictionary) -> bool: return order.get("platoon", -1) == _platoon))
		return
	var men := 0
	var losses := 0
	var lines: PackedStringArray = []
	for company: int in _companies():
		men += units[company].men
		losses += units[company].losses
		var orders := _latest_orders(_since_dawn(company)).get_slice("\n", 0)
		lines.append("%s: %s. %s" % [WarText.units[company], WarText.men(units[company].men), orders])
	_strength.text = "%s left, %d lost." % [WarText.men(men), losses]
	_strength.text += " One Order goes to all of its companies, and they line up side by side with a third of them behind."
	_orders.text = "\n".join(lines)


## The buttons of this level and the numbers there are to choose from.
func _show_choices() -> void:
	for level in _levels.size():
		_levels[level].set_pressed_no_signal(level == _level)
	for group in _groups.get_child_count():
		(_groups.get_child(group) as Button).set_pressed_no_signal(group == _group())
	for division in _division_buttons.get_child_count():
		var button: Button = _division_buttons.get_child(division)
		button.set_pressed_no_signal(division == _war.division())
		button.disabled = WarText.is_the_isthmus and division != _war.division() and not _war.can_go_over_to(division)
	var names: Array = []
	var its := WarText.companies_of(_group())
	var pressed: int = _chosen - its[0]
	match _level:
		Level.BATTALION:
			names = WarText.BATTALIONS
			pressed = pressed / WarSession.battalion_size()
		Level.COMPANY:
			names = its.map(func(company: int) -> String: return WarText.units[company])
		Level.PLATOON:
			names = WarText.PLATOONS
			pressed = _platoon
	for number in _choices.size():
		var choice := _choices[number]
		choice.visible = number < names.size()
		choice.set_pressed_no_signal(number == pressed)
		if choice.visible:
			choice.accessibility_name = names[number]
			choice.disabled = _level == Level.PLATOON and number not in _platoons_left()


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
		_prompt.text = prompt if _picking in FOR_THE_DIVISION else prompt % _name_of_the_chosen()
		if _is_not_there:
			_prompt.text = NOT_THERE[_picking]


## The last two Orders, newest first, and how far each has come.
## The Orders for a company without the one that its day began with.
func _since_dawn(unit: int) -> Array[Dictionary]:
	return _war.unit_orders(unit).slice(1)


func _latest_orders(orders: Array[Dictionary]) -> String:
	var lines: PackedStringArray = []
	for index in range(orders.size() - 1, maxi(orders.size() - 3, -1), -1):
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
	var supply := _war.supply_report()
	if supply:
		_reports.add_child(Ui.label("Supply Report of the Staff at %s" % WarText.clock(supply.written_at), &"QuietLabel"))
		_reports.add_child(Ui.paragraph(WarText.supply_report(supply), SIDE_WIDTH - 30.0))
	if arrived.is_empty():
		_reports.add_child(Ui.label("None yet.", &"QuietLabel"))
	for report in arrived:
		var facts := [WarText.units[report.unit], WarText.clock(report.written_at), WarText.CARRIERS[report.carrier], WarText.clock(report.arrives_at)]
		_reports.add_child(Ui.label("%s at %s, by %s, here at %s" % facts, &"QuietLabel"))
		_reports.add_child(Ui.paragraph(WarText.unit_news(report.read_claim, report.read_losses, report.read_enemies), SIDE_WIDTH - 30.0))
		if report.contradicts:
			_reports.add_child(Ui.label("An earlier Report gave higher losses.", &"QuietLabel"))


func _pick(place: Vector2i) -> void:
	match _picking:
		GUNS:
			_war.shell(place)
		FORT:
			_is_not_there = not _war.a_fort_can_fire_at(place)
			_war.ask_a_fort(place)
		BURN:
			_war.burn(place)
		STRIKE, FIGHTERS, SCOUTS:
			_war.ask_for_aircraft(_picking, place)
		BUNKER:
			_is_not_there = not _war.can_build_a_bunker_at(place)
			_war.build_a_bunker(place)
		_:
			_order(_picking, place)
	if _is_not_there:
		return
	_works_of = -1
	pick_a_place_for("")


func _order(task: String, place: Vector2i) -> void:
	match _level:
		Level.REGIMENT:
			_war.order_regiment(_group(), task, place)
		Level.BATTALION:
			_war.order_battalion(_chosen / WarSession.battalion_size(), task, place)
		Level.COMPANY:
			_war.order_unit(_chosen, task, place)
		Level.PLATOON:
			_war.order_platoon(_chosen, _platoon, task == "attack", place)


func _demand_report() -> void:
	for company: int in _companies():
		_war.demand_unit_report(company)


func _prioritise(priority: String) -> void:
	for company: int in _companies():
		_war.prioritise(company, priority)


func _send_radio() -> void:
	_war.send_unit_radio(_chosen)


func _send_engineers() -> void:
	_war.send_unit_engineers(_chosen)


func _remove_commander() -> void:
	_war.remove_commander(_chosen)


func _execute_commander() -> void:
	_war.execute_commander(_chosen)
