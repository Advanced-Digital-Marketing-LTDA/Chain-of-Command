class_name GeneralScreen
extends CanvasLayer
## What the Branch General or a Division General knows and decides. It never shows the truth, only Reports.
## At the top stands who they are and what they were ordered, on the right whoever the next Order goes to, the
## Reports or the whole division, and below the map what the division as a whole can do.

signal surrendered
## The player wants to lead this platoon, or this squad of it, in person.
signal taken(post: String, platoon: Vector2i, squad: int)
## The player wants to be the general of another division.
signal goes_over(division: int)

const RULES := "Hold Summa and the Lähde road junction for five nights in a row to win, or take the Soviet guns and supply road. Ringed flags show who held these at midnight. The rest of the map comes from Reports, and fades as they get old. Infantry digs in after two hours in one place. A higher skill gets your Orders out faster. The mouse wheel zooms the map, and dragging with the right button moves it."
const RULES_OF_THE_ISTHMUS := "The generals above you order every evening which line to hold or what to attack. Obeying raises your Standing if it ends well. So does ignoring them if you turn out to be right, and it costs much more if you don't. Below 25 you lose your Post. Your division's front moves once most of its companies are at another line. Flags show who holds the Strategic Points, and the rest of the map comes from Reports. The mouse wheel zooms, and dragging with the right button moves the map."
const PLACE_TASKS: Array[String] = ["defend", "attack", "withdraw_to"]
## What the player chooses and gives Orders to, from the biggest to the smallest.
enum Level { REGIMENT, BATTALION, COMPANY, PLATOON }
const LEVELS: Array[String] = ["Regiment", "Battalions", "Companies", "Platoons"]
const ENEMIES: Array[String] = ["regiment", "battalion", "company", "platoon"]
const LEVEL_SIGNS: Array[String] = ["III", "II", "I", "•••"]
const GUNS := "guns"
const FORT := "fort"
const BURN := "burn"
const BUNKER := "bunker"
const MEND := "mend"
const AUTOMATE_REPAIRS := "Automate repairs"
## What the corps can be asked for.
const STRIKE := "close_support"
const FIGHTERS := "air_patrol"
const SCOUTS := "reconnaissance"
const SUPPLIES := "supply_drop"
## What the whole division does at a place, and not a unit of it.
const FOR_THE_DIVISION: Array[String] = [GUNS, FORT, BURN, BUNKER, MEND, STRIKE, FIGHTERS, SCOUTS, SUPPLIES]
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
	GUNS: "Choose where the guns should fire, inside one of the circles. They hit anyone who is there. Click, or use the arrow keys and Enter. Esc cancels.",
	FORT: "Choose where the coastal fort should fire, inside its circle. It hits anyone who is there. Click, or use the arrow keys and Enter. Esc cancels.",
	BURN: "Choose the houses that your men should burn. The nearest platoon lights them if it is within 800 m. Click, or use the arrow keys and Enter. Esc cancels.",
	BUNKER: "Choose the trench where a concrete bunker should be built. It takes 146 days without a fight there. Click, or use the arrow keys and Enter. Esc cancels.",
	MEND: "Choose the bunker, or the cut in a railway or road, that the repair crews should go to first. Click, or use the arrow keys and Enter. Esc cancels.",
	STRIKE: "Choose the troops that the bombers should hit. Their bombs fall up to 300 m from there and hit anyone. Click, or use the arrow keys and Enter. Esc cancels.",
	FIGHTERS: "Choose where the fighters should wait for Soviet aircraft. Click, or use the arrow keys and Enter. Esc cancels.",
	SCOUTS: "Choose where an aircraft should look for the enemy. Click, or use the arrow keys and Enter. Esc cancels.",
	SUPPLIES: "Choose the men who are cut off and need supplies. Click, or use the arrow keys and Enter. Esc cancels.",
}
## Why nothing can be done at the place that was picked.
const NOT_THERE: Dictionary[String, String] = {
	GUNS: "That is too far for our guns. Choose a place inside one of the circles.",
	FORT: "No fort can fire there now. It has to be within reach, held by the Finns, and done with its last mission.",
	BUNKER: "Bunkers are built in the trenches of the map, where one is missing. Choose a place closer to one.",
	MEND: "Nothing that we hold is broken there. The Overview tab lists what is.",
}

const COSTS_THE_BATTLE := "The Soviets win the battle if you surrender."
const COSTS_THE_DIVISION := "Everyone in your division becomes a prisoner, and the war goes on without it. You go on as the general of the nearest other division, from zero."

var _war: WarSession
var _map: SituationMap
var _desk: Desk
var _relations: Label
var _weather: Label
## What the Staff keeps count of.
var _staff: Label
var _rules: Label
## The name of the division, which opens the list of all of them.
var _division: Button
var _divisions: DropDown
var _division_buttons: Array[Button] = []
## Who the player is there.
var _leader: Label
var _generals: Label
## The last Order from above, and who wrote it when.
var _order_from: Label
var _from_above: Label
var _groups: HBoxContainer
## What only those are for whom the general commands.
var _covers: Label
var _levels: Array[Button] = []
var _level := Level.COMPANY
var _choices: Array[Button] = []
var _name: Label
var _place: Label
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
var _supplies: VBoxContainer
var _of_its_commander: VBoxContainer
var _surrender: Button
## What it costs to surrender.
var _cost := Ui.label("")
var _surrenders := Ui.button("", surrendered.emit)
## Asks once more before the battle is given up.
var _sure: VBoxContainer
var _reports: ReportList
var _reports_shown := -1
## The place by which the enemy cuts off each company that no supplies can reach.
var _cut_off := {}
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
## What the corps has answered last.
var _air: Label
## Whether the aircraft that the division asks for wait for good weather.
var _waits := CheckBox.new()
var _flights: Flights
var _repairs := RepairList.new()
## Around what the player has chosen in the list of repairs.
var _marker: MarkedPlace
## Says how many engineers are free.
var _free_engineers := Ui.paragraph("", Desk.TEXT_WIDTH)
var _automate_repairs: Button
var _air_overview: AirOverview
var _automate: Button
var _for_the_isthmus: Array[Control] = []
## The minute of the war whose fieldworks are on the map.
var _works_of := -1


func _ready() -> void:
	_desk = Desk.new(self)
	_build_the_top(_desk.top)
	_map = SituationMap.new()
	_map.mark_pressed.connect(_choose_mark)
	_map.place_pressed.connect(_pick)
	_flights = Flights.new(_map.spot, _map.key)
	_map.add_child(_flights)
	_marker = MarkedPlace.new(_map)
	_prompt = _desk.show_map(_map)
	_build_support(_desk.bottom)
	_build_unit(_desk.add_tab(Desk.ORDERS))
	_reports = ReportList.new(Desk.TEXT_WIDTH)
	_desk.add_tab(Desk.REPORTS).add_child(_reports)
	_air_overview = AirOverview.new(_desk.add_tab(Desk.AIR))
	_build_overview(_desk.add_tab(Desk.OVERVIEW))
	_divisions = DropDown.new(_division)
	add_child(_divisions)


func _build_the_top(top: HBoxContainer) -> void:
	var who := VBoxContainer.new()
	who.add_theme_constant_override("separation", 2)
	_division = Button.new()
	_division.focus_mode = Control.FOCUS_NONE
	_division.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	_division.tooltip_text = "Become the general of another division."
	who.add_child(_division)
	_leader = Ui.label("", &"SmallLabel")
	who.add_child(_leader)
	top.add_child(who)
	var order := VBoxContainer.new()
	order.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	order.add_theme_constant_override("separation", 2)
	_order_from = Ui.label("", &"SmallLabel")
	order.add_child(_order_from)
	_from_above = Ui.paragraph("", 0.0)
	order.add_child(_from_above)
	top.add_child(order)
	_relations = Ui.label("")
	_relations.mouse_filter = Control.MOUSE_FILTER_STOP
	_relations.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	top.add_child(_relations)


## What the whole division can do at a place on the map.
func _build_support(bottom: VBoxContainer) -> void:
	_air = Ui.paragraph("", 0.0, &"SmallLabel")
	bottom.add_child(_air)
	var row := HFlowContainer.new()
	bottom.add_child(row)
	_add_place_button(row, GUNS, "", "G")
	_add_place_button(row, FORT, "", "F")
	for mission: String in WarText.ASKED_FOR:
		_add_place_button(row, mission, WarText.AIR_MISSIONS[mission], {STRIKE: "T", FIGHTERS: "V", SCOUTS: "L", SUPPLIES: "S"}[mission])
		_place_buttons[mission].hide()
	_add_place_button(row, BURN, "Burn a village", "B")
	_add_place_button(row, BUNKER, "Build a bunker", "K")
	_add_place_button(row, MEND, "Repair", "M")
	_waits.text = "Aircraft wait for good weather"
	_waits.tooltip_text = "If the weather is bad, the aircraft that you ask for look again each day at the same time. Without this they stay at home."
	_waits.focus_mode = Control.FOCUS_NONE
	row.add_child(_waits)
	_relief = Ui.tagged("", "R", func() -> void: _war.ask_for_relief())
	row.add_child(_relief)
	_automate = AirDesk.make_the_automate_button(func() -> void: AirDesk.automate(_war))
	row.add_child(_automate)
	for task in FOR_THE_DIVISION:
		if task != GUNS:
			_for_the_isthmus.append(_place_buttons[task])
	_for_the_isthmus.append_array([_relief, _air, _waits, _automate])


func _build_overview(stack: VBoxContainer) -> void:
	_generals = Ui.paragraph("", Desk.TEXT_WIDTH)
	stack.add_child(_generals)
	_weather = Ui.paragraph("", Desk.TEXT_WIDTH)
	Ui.section(stack, "Weather").add_child(_weather)
	_staff = Ui.paragraph("", Desk.TEXT_WIDTH)
	Ui.section(stack, "Supplies and skill").add_child(_staff)
	var repairs := Ui.section(stack, "Repairs")
	_automate_repairs = Ui.button(AUTOMATE_REPAIRS, func() -> void: _war.automate_repairs(not _war.are_repairs_automatic()), &"TaggedChoice")
	_automate_repairs.toggle_mode = true
	_automate_repairs.tooltip_text = "Engineers and railway crews find their own work. Otherwise they wait until you send them, with Repair or Send engineers."
	repairs.add_child(_automate_repairs)
	repairs.add_child(_free_engineers)
	_repairs.chosen.connect(func(at: Vector2i) -> void: _marker.mark(at))
	repairs.add_child(_repairs)
	var rules := Ui.section(stack, "How you win and how you are judged")
	rules.add_child(Ui.button("Rules", func() -> void: _rules.visible = not _rules.visible))
	_rules = Ui.paragraph("", Desk.TEXT_WIDTH, &"QuietLabel")
	rules.add_child(_rules)
	_build_surrender(Ui.section(stack, "Giving up"))


## Divisions come during the war, and get other names and generals.
func name_the_generals() -> void:
	var list := _divisions.stack
	for old in list.get_children():
		list.remove_child(old)
		old.queue_free()
	var all := _war.divisions_now()
	_division_buttons.clear()
	Ui.by_front(list, all, func(number: int) -> Button:
		var button := Ui.button(all[number].name, goes_over.emit.bind(number))
		button.toggle_mode = true
		button.tooltip_text = "Take over from %s." % WarText.commander(all[number].general)
		_division_buttons.append(button)
		return _divisions.closes_it(button))
	if WarText.is_the_isthmus:
		var forces := _war.own_forces()
		_generals.text = _who_leads(forces)
		_division.text = all[_war.division()].name
		_leader.text = "%s, skill %d%%" % [forces.general.name, forces.general.skill]
	_offer_the_groups()


func _build_surrender(stack: VBoxContainer) -> void:
	_surrender = Ui.button("Surrender", _ask_to_surrender.bind(true), &"DangerButton")
	stack.add_child(_surrender)
	_sure = VBoxContainer.new()
	_cost.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_cost.custom_minimum_size.x = Desk.TEXT_WIDTH
	_sure.add_child(_cost)
	_surrenders.theme_type_variation = &"DangerButton"
	var answers := HBoxContainer.new()
	answers.add_child(_surrenders)
	answers.add_child(Ui.button("Fight on", _ask_to_surrender.bind(false)))
	Ui.share(answers)
	_sure.add_child(answers)
	stack.add_child(_sure)


func _ask_to_surrender(asks: bool) -> void:
	_cost.text = COSTS_THE_DIVISION if WarText.is_the_isthmus else COSTS_THE_BATTLE
	_surrenders.text = "Surrender now" if WarText.is_the_isthmus else "Give up the battle"
	_surrender.visible = not asks
	_sure.visible = asks


func _build_unit(stack: VBoxContainer) -> void:
	_build_the_choice(stack)
	_name = Ui.paragraph("", Desk.TEXT_WIDTH, &"TitleLabel")
	stack.add_child(_name)
	_place = Ui.paragraph("", Desk.TEXT_WIDTH, &"QuietLabel")
	stack.add_child(_place)
	_strength = Ui.paragraph("", Desk.TEXT_WIDTH)
	stack.add_child(_strength)
	_covers = Ui.paragraph("It delays the Soviets from line to line, until you order it somewhere else.", Desk.TEXT_WIDTH)
	stack.add_child(_covers)
	var tasks := GridContainer.new()
	tasks.columns = 2
	for task in PLACE_TASKS:
		_add_place_button(tasks, task, WarText.UNIT_TASKS[task], {"defend": "D", "attack": "A", "withdraw_to": "W"}[task])
	_add_place_button(tasks, "patrol", WarText.UNIT_TASKS["patrol"], "P")
	tasks.add_child(Ui.tagged(WarText.UNIT_TASKS["send_report"], "", _demand_report))
	_engineers = Ui.tagged("", "", _send_engineers)
	tasks.add_child(_engineers)
	_radio = Ui.tagged("", "", _send_radio)
	tasks.add_child(_radio)
	Ui.share(tasks)
	stack.add_child(tasks)
	_orders = Ui.paragraph("", Desk.TEXT_WIDTH, &"QuietLabel")
	stack.add_child(_orders)
	_supply_row = HBoxContainer.new()
	for priority in WarText.PRIORITIES:
		var button := Ui.button(WarText.PRIORITIES[priority], _prioritise.bind(priority))
		button.toggle_mode = true
		_priorities[priority] = button
		_supply_row.add_child(button)
	Ui.share(_supply_row)
	_supplies = Ui.section(stack, "Supplies")
	_supplies.add_child(_supply_row)
	_build_its_commander(stack)
	_build_the_leads(stack)
	_for_a_company.append_array([_place, _place_buttons["patrol"], _engineers, _radio])


## Who the next Order goes to: the level, the regiment, and the number of the unit in it.
func _build_the_choice(stack: VBoxContainer) -> void:
	var levels := HBoxContainer.new()
	levels.add_theme_constant_override("separation", 2)
	for level in LEVELS.size():
		var button := Ui.with_a_sign(LEVELS[level], LEVEL_SIGNS[level], show_level.bind(level))
		button.toggle_mode = true
		button.tooltip_text = "Key F%d" % (level + 1)
		_levels.append(button)
		levels.add_child(button)
	Ui.share(levels)
	stack.add_child(levels)
	_groups = HBoxContainer.new()
	_groups.add_theme_constant_override("separation", 2)
	stack.add_child(_groups)
	var choices := HFlowContainer.new()
	choices.add_theme_constant_override("h_separation", 2)
	for number in MOST_CHOICES:
		var choice := Ui.button("%d" % (number + 1), choose.bind(number), &"ChoiceButton")
		choice.toggle_mode = true
		_choices.append(choice)
		choices.add_child(choice)
	Ui.share(choices)
	stack.add_child(choices)


func _build_its_commander(stack: VBoxContainer) -> void:
	_of_its_commander = Ui.section(stack, "Its commander")
	_record = Ui.paragraph("", Desk.TEXT_WIDTH)
	_of_its_commander.add_child(_record)
	_regard = Ui.paragraph("", Desk.TEXT_WIDTH, &"QuietLabel")
	_of_its_commander.add_child(_regard)
	_punish = [Ui.button("Remove commander", _remove_commander, &"DangerButton"), Ui.button("Execute commander", _execute_commander, &"DangerButton")]
	var punish := HBoxContainer.new()
	for button in _punish:
		punish.add_child(button)
	Ui.share(punish)
	_of_its_commander.add_child(punish)


func _build_the_leads(stack: VBoxContainer) -> void:
	_leads = Ui.section(stack, "Lead it in person")
	var as_leader := HBoxContainer.new()
	_offer(as_leader, "Lead this platoon", "platoon_leader", 0)
	_leads.add_child(as_leader)
	for row: Array in [["Lead one of its squads", "squad_leader"], ["Be a soldier in one of its squads", "soldier"]]:
		_leads.add_child(Ui.label(row[0], &"SmallLabel"))
		var squads := HBoxContainer.new()
		for squad in SQUADS:
			_offer(squads, "Squad %d" % (squad + 1), row[1], squad)
		_leads.add_child(squads)
	for row in _leads.get_children():
		if row is HBoxContainer:
			Ui.share(row)


func _add_place_button(row: Container, task: String, text: String, key: String) -> void:
	var button := Ui.tagged(text, key, pick_a_place_for.bind(task), &"TaggedChoice")
	button.toggle_mode = true
	_place_buttons[task] = button
	row.add_child(button)


func show_the_next_tab() -> void:
	_desk.show_the_next_tab()


func begin(war: WarSession, walk: IsthmusWalk) -> void:
	_war = war
	_reports_shown = -1
	_reports.start_over()
	_desk.forget_the_news()
	_chosen = 0
	_map.begin(walk)
	_rules.text = RULES_OF_THE_ISTHMUS if WarText.is_the_isthmus else RULES
	_rules.hide()
	_division.visible = WarText.is_the_isthmus
	_desk.offer_tab(Desk.AIR, WarText.is_the_isthmus)
	_leader.visible = WarText.is_the_isthmus
	_generals.visible = WarText.is_the_isthmus
	_order_from.visible = WarText.is_the_isthmus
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
	_level = Level.COMPANY
	pick_a_place_for("")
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
		var button := Ui.button(groups[group].trim_prefix("Infantry Regiment ").trim_prefix("Group "), _choose_group.bind(group), &"ChoiceButton")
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
	_desk.show_tab(Desk.ORDERS)
	_level = level
	if level == Level.BATTALION and _covers_the_main_line():
		_chosen = 0
	pick_a_place_for("")


## Chooses the battalion, the company or the platoon that the next Orders go to, by its number.
func choose(number: int) -> void:
	_desk.show_tab(Desk.ORDERS)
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
	_desk.show_tab(Desk.ORDERS)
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
			return WarText.battalion(_chosen / WarSession.battalion_size())
		Level.PLATOON:
			return "%s of the %s" % [WarText.PLATOONS[_platoon], WarText.units[_chosen]]
	return WarText.units[_chosen]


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
	if _place_buttons[task].is_visible_in_tree() and not _place_buttons[task].disabled:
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
		_cut_off = supply.get("cut_off", {})
		_read_reports(units.size())
		_desk.count_the_news(Desk.REPORTS, arrived)
	var guns := _war.guns()
	_map.show_cut_roads(_war.cut_roads())
	_map.show_closed_places(_closed_places())
	_map.show_sector(_marks(units), _war.known_enemies(), _war.strategic_points(), guns, _war.unix_time())
	# The enemy is shown in units of the same size as the player's own. Platoons are as they were seen.
	var none: Array[Dictionary] = []
	_map.show_enemy_units(none if _level == Level.PLATOON else _war.enemies_as(ENEMIES[_level]))
	_map.show_tank_guns(_war.known_tank_guns())
	_flights.show_flights(_war.flights_in_the_air())
	if WarText.is_the_isthmus:
		_map.show_lines(_war.lines())
		_show_the_order_from_above()
		_show_the_defenses()
		_map.show_railways(_war.railway_map())
		_map.show_supplies(_war.supply_station(), _war.trucks_on_the_way(), _war.sleds_on_the_way())
	_show_unit(units)
	_show_guns(guns)
	# A text that changes and changes back in one frame is laid out again each time.
	var weather := WarText.forecast(_war.forecast())
	if WarText.is_the_isthmus:
		weather += "\n" + WarText.ice(_war.ice())
	_weather.text = weather
	var relations := _war.relations()
	_relations.text = "Standing %d    Trust %d    Fear %d" % [relations.standing, relations.trust, relations.fear]
	_relations.tooltip_text = "Your Standing with %s, and how much your commanders trust and fear you." % WarText.superior()
	_show_the_staff()


func _closed_places() -> Array[Vector2i]:
	var closed: Array[Vector2i] = []
	for places: Array in _cut_off.values():
		for place: Vector2i in places:
			if place not in closed:
				closed.append(place)
	return closed


func _show_the_staff() -> void:
	var lines: PackedStringArray = []
	for station in _war.supply_station():
		lines.append("Your supplies come in %s." % WarText.where(station))
	var came := _war.arrived()
	if came:
		lines.append("Came to the depots since midnight: %d shells and %s." % [came.shells, WarText.men(came.men)])
	if not WarText.is_the_isthmus:
		lines.append(WarText.supply(_war.supply_points()))
		lines.append("Your skill as a General: %d%%. %s" % [_war.general_skill(), WarText.nights(_war.nights_held())])
	var surrounded := _war.surrounded()
	if surrounded:
		lines.append("%s Soviets are surrounded. Hold the road behind them and they starve." % surrounded)
	var leaders := _war.leaders_skill()
	lines.append("Skill of the Platoon Leaders: ours %d%%, Soviet %d%%." % [leaders.x, leaders.y])
	_staff.text = "\n".join(lines)
	_automate_repairs.set_pressed_no_signal(_war.are_repairs_automatic())
	var engineers := _war.engineers()
	_free_engineers.text = "%d of %d platoons of engineers are free." % [engineers.free, engineers.all]
	_repairs.show_repairs(_war, _war.strategic_points())


func _show_the_defenses() -> void:
	var forts := _war.forts()
	var minute := WarText.minute(_war.unix_time())
	if minute != _works_of:
		_works_of = minute
		_map.show_fieldworks(_war.fieldworks(), forts)
	var fort := _place_buttons[FORT]
	fort.visible = not forts.is_empty()
	fort.text = "Fort, %d shells" % forts.reduce(func(all: int, one: Dictionary) -> int: return all + one.shells, 0)
	if not fort.visible and _picking == FORT:
		pick_a_place_for("")
	var answers := _war.air_answers()
	_air.visible = not answers.is_empty()
	if answers:
		_air.text = WarText.air_answer(answers[-1])
	_map.show_the_air(answers.filter(func(answer: Dictionary) -> bool: return answer.refusal == "" and answer.arrives_at > _war.unix_time()), _war.anti_aircraft_guns())
	_automate.set_pressed_no_signal(_war.is_air_automatic())
	_desk.count_the_arrivals(Desk.AIR, _air_overview.show_war(_war, [_war.own_corps()], _war.strategic_points()))
	for fleet: Dictionary in _war.air_support():
		_offer_aircraft(fleet)
	var relief := _war.relief()
	_relief.visible = relief.is_broken or relief.is_asked_for
	_relief.disabled = relief.is_asked_for
	_relief.text = "Asked to be pulled out" if relief.is_asked_for else "Ask to be pulled out"


## Each kind can be asked for once a day.
func _offer_aircraft(fleet: Dictionary) -> void:
	var button := _place_buttons[fleet.mission]
	button.show()
	button.text = WarText.aircraft_left(fleet.mission, fleet)
	button.disabled = not fleet.can_be_asked_for or not WarText.can_set_out(fleet)
	if fleet.is_asked_for:
		button.tooltip_text = "The corps has to answer you."
	elif not fleet.can_be_asked_for:
		button.tooltip_text = "You have asked for these today. You can ask again tomorrow."
	else:
		button.tooltip_text = "Ask the Corps General, once a day. " + WarText.fleet(fleet)
	if button.disabled and _picking == fleet.mission:
		pick_a_place_for("")


func _show_the_order_from_above() -> void:
	var order := _war.order_from_above()
	_order_from.visible = not order.is_empty()
	if order.is_empty():
		_from_above.text = "No Orders from above yet."
		return
	_order_from.text = "Order from %s, written at %s, here at %s" % [order.from, WarText.clock(order.written_at), WarText.clock(order.arrived_at)]
	_from_above.text = WarText.from_above(order)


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
	_reports.show_reports(_war.supply_report(), arrived)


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
				marks.append(_together(its, WarText.battalion(battalion), WarText.ROMAN[battalion % WarText.ROMAN.size()]))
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
	mark.merge({"men": known.men, "losses": known.losses, "ways": [], "is_cut_off": unit in _cut_off})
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
	var all := {"name": its_name, "label": label, "men": 0, "losses": 0, "platoons": [] as Array[Vector2i], "labels": [] as Array[String], "ways": [], "written_at": companies[0].written_at, "located_at": PackedInt64Array(), "seen_at": 0, "is_cut_off": false}
	for company in companies:
		all.is_cut_off = all.is_cut_off or company.is_cut_off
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
		"is_cut_off": company.is_cut_off,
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
	_of_its_commander.visible = _level != Level.PLATOON
	_supplies.visible = _level != Level.PLATOON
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
	_name.text = WarText.units[_chosen]
	_place.text = where[0].to_upper() + where.substr(1)
	var temperament := _war.unit_temperament(_chosen)
	var record := _war.unit_service_record(_chosen, WarText.SERVICE_RECORDS[temperament].size())
	_show_its_commander(unit, _war.unit_commander(_chosen), temperament, record, _war.unit_strength(_chosen), " Fights of the company: %d." % unit.fights)
	_strength.text = WarText.strength(unit)
	var none_are_free: bool = _war.engineers().free == 0
	_engineers.disabled = unit.engineers_sent or none_are_free
	_engineers.text = "Engineers sent" if unit.engineers_sent else ("No engineers free" if none_are_free else "Send engineers")
	_radio.visible = unit.radio_needs != ""
	if _radio.visible:
		_radio.text = WarText.RADIO_HELP[unit.radio_needs]
	_orders.text = _latest_orders(_since_dawn(_chosen))


func _show_its_commander(officer: Dictionary, its_name: String, temperament: String, record: int, strength: String, more := "") -> void:
	_record.text = "%s. %s %s" % [its_name, WarText.SERVICE_RECORDS[temperament][record], WarText.STRENGTHS[strength]]
	_regard.text = "Standing with you %d, trust in you %d, fear of you %d.%s" % [officer.standing, officer.trust, officer.fear, more]
	_regard.visible = not officer.awaits_a_replacement
	if officer.awaits_a_replacement:
		_record.text = "A new commander is on the way. It takes 20 to 35 minutes."
	for button in _punish:
		button.disabled = officer.awaits_a_replacement


## The number of the officer who leads the chosen regiment, battalion or covering group.
func _superior() -> int:
	var above := _war.superiors_of(_chosen)
	return above[0] if _level == Level.REGIMENT else above[-1]


## The regiment, a battalion or a single platoon.
func _show_more_or_less(units: Array[Dictionary]) -> void:
	_name.text = _name_of_the_chosen()
	if _level == Level.PLATOON:
		var index := _platoons_left().find(_platoon)
		var place := WarText.where(units[_chosen].platoons[index]) if index >= 0 else "nobody left"
		_strength.text = "It is %s. Its company passes your Order on, and the other platoons stay." % place
		_orders.text = _latest_orders(_war.unit_orders(_chosen).filter(func(order: Dictionary) -> bool: return order.get("platoon", -1) == _platoon))
		return
	var superior := _war.superiors()[_superior()]
	var record := _war.superior_service_record(_superior(), WarText.SERVICE_RECORDS[superior.temperament].size())
	_show_its_commander(superior, superior.name, superior.temperament, record, superior.strength)
	var men := 0
	var losses := 0
	var lines: PackedStringArray = []
	for company: int in _companies():
		men += units[company].men
		losses += units[company].losses
		var orders := _latest_orders(_since_dawn(company)).get_slice("\n", 0)
		lines.append("%s: %s. %s" % [WarText.units[company], WarText.men(units[company].men), orders])
	_strength.text = "%s left, %d lost. One Order goes to all of its companies, and they gather close to the place, on dry land." % [WarText.men(men), losses]
	_orders.text = "\n".join(lines)


## The buttons of this level and the numbers there are to choose from.
func _show_choices() -> void:
	for level in _levels.size():
		_levels[level].set_pressed_no_signal(level == _level)
	for group in _groups.get_child_count():
		var button: Button = _groups.get_child(group)
		button.set_pressed_no_signal(group == _group())
		# Gold is only for what the Order goes to.
		button.theme_type_variation = &"ChoiceButton" if _level == Level.REGIMENT else &""
	for division in _division_buttons.size():
		var button := _division_buttons[division]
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
	button.text = "Guns, %d shells" % guns.shells
	button.disabled = guns.shells < guns.shells_a_mission or guns.positions.is_empty()
	button.tooltip_text = ""
	if guns.positions.is_empty():
		button.tooltip_text = "No guns can fire: the enemy is too close to them, or there are none."
	elif button.disabled:
		button.tooltip_text = "Too few shells are left. One mission takes %d." % guns.shells_a_mission
	if button.disabled and _picking == GUNS:
		pick_a_place_for("")
	for task in _place_buttons:
		_place_buttons[task].set_pressed_no_signal(task == _picking)
	_desk.show_prompt(_picking != "")
	_map.aims_with = _picking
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
	var superiors := _war.superiors()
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
		lines.append_array(WarText.passed_on(order.passed_on, superiors))
	return "\n".join(lines)


func _pick(place: Vector2i) -> void:
	match _picking:
		GUNS:
			_is_not_there = not _war.guns_reach(place)
			_war.shell(place)
		FORT:
			_is_not_there = not _war.a_fort_can_fire_at(place)
			_war.ask_a_fort(place)
		BURN:
			_war.burn(place)
		STRIKE, FIGHTERS, SCOUTS, SUPPLIES:
			_war.ask_for_aircraft(_picking, place, _waits.button_pressed)
		BUNKER:
			_is_not_there = not _war.can_build_a_bunker_at(place)
			_war.build_a_bunker(place)
		MEND:
			_is_not_there = not _war.can_mend_at(place)
			_war.mend_first(place)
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
	if _level == Level.COMPANY:
		_war.remove_commander(_chosen)
	else:
		_war.remove_superior(_superior())


func _execute_commander() -> void:
	if _level == Level.COMPANY:
		_war.execute_commander(_chosen)
	else:
		_war.execute_superior(_superior())


## How far down the map begins.
func map_from() -> float:
	return _desk.map_from()
