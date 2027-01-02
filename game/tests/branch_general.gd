extends "res://tests/playtest.gd"

## Behind the line, where a company from there gets without a fight.
const QUIET := Vector2i(6500, 5300)
const SUMMA := Vector2i(3300, 2650)


func _init() -> void:
	# The Finns still hold a major Strategic Point after the first day.
	war_seed = 2


func play() -> void:
	await begin_in_summa("general")
	var war: WarSession = game.war
	check(war.is_paused() and _arrived().is_empty(), "the day starts paused, with no Reports")
	check(not game.get_node("Battlefield").visible, "the battlefield is out of sight")
	var platoons := 0
	for unit in war.units():
		platoons += unit.platoons.size()
	check(platoons == 54 and _has_chosen(WarText.units[0]), "all 54 platoons of the regiment are there, and one company is chosen")
	check(not war.strategic_points().is_empty() and game._general._map._points == war.strategic_points(), "the Strategic Points are on the map")
	check(war.known_tank_guns().size() == 2 and game.get_node("GeneralScreen")._map._tank_guns == war.known_tank_guns(), "both anti-tank guns are on the map")
	check(WarText.SERVICE_RECORDS[war.unit_temperament(0)].any(reads), "the commander's service record is shown")
	check(not reads(war.unit_temperament(0)), "their Temperament isn't named")
	check(war.unit_truths().is_empty() and war.sector_truth().is_empty(), "the truth stays hidden")

	await click_map(war.units()[5].platoons[0])
	check(_has_chosen(WarText.units[5]), "clicking a platoon on the map chooses its company")
	await click_map(QUIET)
	check(_has_chosen(WarText.units[5]) and war.unit_orders(5).size() == 1, "a click elsewhere on the map sends nobody")
	await _check_levels(war)
	await _check_the_signs()
	_check_the_colors()
	await _check_zoom()
	await _check_priorities(war)
	await press_key(KEY_6)
	var feared: int = war.relations().fear
	await press_button("Remove commander")
	check(war.units()[5].awaits_a_replacement and war.relations().fear > feared and _shows_the_relations(war), "removing a commander spreads Fear")
	check(not game._general._regard.visible, "nobody knows what the new commander thinks")

	var before := range(9).map(func(unit: int) -> int: return war.unit_orders(unit).size())
	await press_key(KEY_5)
	check(_has_chosen(WarText.units[4]), "a number chooses a company")
	var free: int = war.engineers().free
	await press_button("Send engineers")
	check(war.units()[4].engineers_sent and not war.units()[5].engineers_sent, "engineers go to the chosen company")
	check(war.engineers().free < free, "and are free no more")
	await press_button("Defend")
	check(_asks_for_a_place("defend", WarText.units[4]), "the game asks for a place")
	await press_key(KEY_ESCAPE)
	await click_map(QUIET)
	check(war.unit_orders(4).size() == before[4], "an Order that was called off isn't sent")
	await press_button("Defend")
	await click_map(QUIET)
	var order: Dictionary = war.unit_orders(4).back()
	check(order.task == "defend" and Vector2(order.to).distance_to(QUIET) < 10.0, "a company is sent to the place that was clicked")
	check(order.carrier == "" and _lists_the_order("defend"), "the Order waits for the Staff")
	await click_map(SUMMA)
	check(war.unit_orders(4).size() == before[4] + 1, "one click sends one Order")
	await press_key(KEY_6)
	await press_button("Withdraw to")
	await press_key(KEY_UP)
	await press_key(KEY_RIGHT)
	check(war.unit_orders(5).size() == before[5], "the arrow keys send nobody")
	await press_key(KEY_ENTER)
	order = war.unit_orders(5).back()
	check(order.task == "withdraw_to" and order.to == Vector2i(3600, 3100), "Enter sends the company to the place under the target")
	await press_key(KEY_ENTER)
	check(war.unit_orders(5).size() == before[5] + 1, "Enter does nothing when no place is asked for")
	await press_key(KEY_5)
	await press_key(KEY_G)
	await click_map(SUMMA)
	var guns := war.guns()
	check(guns.missions.size() == 1 and shows([guns.shells], game._general._place_buttons[GeneralScreen.GUNS]), "the guns are told to fire, with the shells they have")
	await press_button("Send a Report")
	check(war.unit_orders(4).back().task == "send_report" and war.unit_orders(4).back().carrier == "" and _lists_the_order("send_report"), "a demand for a Report waits for the Staff")
	var company := war.units()[4]
	check(shows([company.standing, company.trust, company.fear, company.fights], game._general._regard), "each commander has their own Standing, Trust and Fear")
	await press_key(KEY_6)
	await press_key(KEY_P)
	check(_asks_for_a_place("patrol", WarText.units[5]), "the game asks where a Patrol should go")
	await click_map(QUIET)
	order = war.unit_orders(5).back()
	check(order.task == "patrol" and Vector2(order.to).distance_to(QUIET) < 10.0, "a Patrol is sent to the place that was clicked")
	await fast_forward_until(func() -> bool: return _arrived().any(_is_from_a_patrol))
	await frames(2)
	await press_button("Reports")
	check(reads(WarText.CLAIMS["patrol_saw_nobody"]), "the Patrol's Report is read")

	await fast_forward_until(func() -> bool: return _arrived().any(_is_news))
	await frames(2)
	var report: Dictionary = _arrived().filter(_is_news)[0]
	check(reads(WarText.unit_news(report.read_claim, report.read_losses, report.read_enemies)), "the General sees what the Report says")
	check(not game._sounds.heard.has("telephone"), "and nothing rings for it")
	await fast_forward_until(func() -> bool: return not war.known_enemies().is_empty())
	await _check_the_enemy(war)
	await fast_forward_until(func() -> bool: return not war.supply_report().is_empty())
	await frames(2)
	check(reads(WarText.supply_report(war.supply_report())), "the Staff writes a Supply Report")
	check(shows([war.supply_report().trucks], game._general._reports), "it counts the trucks")
	check(shows([war.supply_report().sleds], game._general._reports), "it counts the sleds")
	_check_who_brings_supplies(game._general._map)
	_check_who_is_cut_off()
	# Its commander trusts the General less since the removal, and may refuse.
	var refuses := func(report: Dictionary) -> bool: return report.has_arrived and report.read_claim == "refuses"
	await fast_forward_until(func() -> bool: return _is_at(war.units()[4].platoons, QUIET) or war.unit_reports(4).any(refuses))
	await fast_forward_until(func() -> bool: return war.guns().missions.is_empty())
	var order_to_defend: Dictionary = war.unit_orders(4).filter(func(it: Dictionary) -> bool: return it.task == "defend").back()
	var passed_on: Array = order_to_defend.passed_on.map(func(officer: Dictionary) -> int: return officer.by)
	check(passed_on == Array(war.superiors_of(4)), "the commanders of its regiment and its battalion have passed the Order on")
	await press_key(KEY_5)
	check(order_to_defend.passed_on.all(func(officer: Dictionary) -> bool: return officer.name in game._general._orders.text), "and the General sees who they are")

	var saved := war.save()
	game.save_path = "user://test-general.json"
	game.save_war()
	game.load_war()
	DirAccess.remove_absolute(game.save_path)
	war = game.war
	check(war.is_general() and war.save() == saved, "a saved sector loads")

	await fast_forward_until(func() -> bool: return war.ending() != "")
	await frames(2)
	check(war.unit_truths().size() == 9, "the truth comes out at the end of the day")
	var is_told := func(truth: Dictionary) -> bool: return shows([truth.losses, truth.standing], game._day_end)
	check(war.unit_truths().all(is_told), "the day ends with what has really become of the units")
	check(war.superiors().all(func(superior: Dictionary) -> bool: return reads("%s, %s" % [superior.name, superior.temperament])), "and with what the commanders of regiments and battalions did")
	var panel: Control = game._day_end._panel
	check(root.get_visible_rect().encloses(panel.get_global_rect()), "it all fits on the screen")
	check(is_on_screen("On to 18 December"), "the choices are on the screen")
	var fear: int = war.relations().fear
	await press_button("Execute")
	check(war.relations().fear > fear and war.units().any(func(unit: Dictionary) -> bool: return unit.awaits_a_replacement), "an execution spreads more Fear")
	fear = war.relations().fear
	var fallen: int = war.sector_truth().all_losses
	var points: Array = war.sector_truth().points
	await press_button("On to 18 December")
	check(war.ending() == "" and war.relations().fear == fear and _shows_the_relations(war), "the next day remembers the Fear")
	check(posmod(war.unix_time(), 86400) == 0 and reads(WarText.short_date(war.unix_time())) and reads(WarText.clock(war.unix_time())), "it begins at midnight")
	check(war.strategic_points() == points, "whoever held a Strategic Point still does")
	await press_button("Overview")
	check(shows([war.arrived().shells], game._general._staff), "the shells that came are shown")
	var held: Vector2i = war.supply_points().finns
	check(shows([held.x, held.y, roundi(100.0 * held.x / held.y)], game._general._staff), "the share of the supplies that gets through is shown")
	check(shows([war.general_skill()], game._general._staff), "the General's own skill is shown")
	check(shows([war.engineers().free, war.engineers().all], game._general._free_engineers), "the engineers who are free are counted")
	for _press in 2:
		var were_automatic := war.are_repairs_automatic()
		await press_button(GeneralScreen.AUTOMATE_REPAIRS)
		check(war.are_repairs_automatic() != were_automatic, "repairs are automated, or not any more")
	var nights: Vector2i = war.nights_held()
	check(shows([nights.x, nights.y], game._general._staff), "the nights that the Finns have held on are shown")
	await fast_forward_until(func() -> bool: return war.ending() != "")
	check(war.sector_truth().all_losses >= fallen, "the battle goes on")
	await press_button("Start a new war")
	await begin_in_summa("general")
	await fast_forward_until(_asks_for_a_radio)
	war = game.war
	var asks := war.units().find_custom(_needs_a_radio)
	await press_key(KEY_1 + asks as Key)
	await press_button(WarText.RADIO_HELP[war.units()[asks].radio_needs])
	check(not _needs_a_radio(war.units()[asks]), "a company that asks for a radio gets what it needs")
	await press_button("Overview")
	await press_button("Surrender")
	check(war.ending() == "" and game._general._sure.visible, "the game asks before it gives up")
	await press_button("Fight on")
	check(war.ending() == "" and not game._general._sure.visible, "a General who thinks again fights on")
	await press_button("Surrender")
	await press_button("Give up the battle")
	check(war.winner() == "soviets" and war.victory() == "surrender", "a surrender ends the battle at once")
	check(reads(DayEnd.SECTOR_RESULTS["given_up"]) and reads(DayEnd.WINNERS["soviets"]) and not offers("On to 18 December"), "there is no next day")


## One Order for the regiment, a battalion or a platoon.
func _check_levels(war: WarSession) -> void:
	await press_button("Regiment")
	check(_has_chosen(WarText.regiments[0]) and shows([_men_of(war, 0, 9)], game._general._strength), "the regiment can be chosen")
	check(war.superiors()[0].name in game._general._record.text and offers("Remove commander"), "and has a commander of its own")
	await press_button("Attack")
	await click_map(SUMMA)
	check(_companies_ordered(war, "attack") == [0, 1, 2, 3, 4, 5, 6, 7, 8], "an Order goes to all nine companies")
	var places := {}
	for unit in 9:
		places[war.unit_orders(unit).back().to] = true
	check(places.size() == 9, "and each gets a place of its own")
	await press_button("Battalions")
	await press_key(KEY_2)
	check(_has_chosen(WarText.BATTALIONS[1]) and shows([_men_of(war, 3, 6)], game._general._strength), "a battalion can be chosen")
	await press_button("Withdraw to")
	await click_map(QUIET)
	check(_companies_ordered(war, "withdraw_to") == [3, 4, 5], "an Order goes to its three companies")
	await press_button("Platoons")
	await click_map(war.units()[2].platoons[4])
	check(_has_chosen(WarText.PLATOONS[4]) and WarText.units[2] in game._general._name.text, "a click chooses a platoon")
	await press_button("Send to")
	await click_map(SUMMA)
	var order: Dictionary = war.unit_orders(2).back()
	check(order.task == "send_platoon" and order.platoon == 4, "an Order can be for one platoon")
	check(_lists_the_order("send_platoon"), "and is shown with it")
	await press_button("Companies")


## The enemy is shown in units of the size that the general's own are shown in, and platoon by platoon at the end.
func _check_the_enemy(war: WarSession) -> void:
	var map: SituationMap = game._general._map
	war.set_paused(true)
	game._general._desk.show_tab(Desk.ORDERS)
	for level: Array in [["Regiment", "regiment"], ["Battalions", "battalion"], ["Companies", "company"]]:
		await press_button(level[0])
		check(map._enemy_units == MapSigns.by_size(war.enemies_as(level[1])) and not map._enemy_units.is_empty(), "the enemy is on the map in units of up to a %s" % level[1])
	await press_button("Platoons")
	check(map._enemy_units.is_empty() and map._enemies == war.known_enemies(), "and as they were seen")
	await press_button("Companies")
	check_enemy_signs(map, map.show_enemy_units, map._ground.place)
	game._general._desk.show_tab(Desk.REPORTS)


func _men_of(war: WarSession, from: int, to: int) -> int:
	return war.units().slice(from, to).reduce(func(men: int, unit: Dictionary) -> int: return men + unit.men, 0)


## Whether the next Orders go to this one.
func _has_chosen(its_name: String) -> bool:
	return game._general._name.is_visible_in_tree() and game._general._name.text.begins_with(its_name)


func _asks_for_a_place(task: String, whose: String) -> bool:
	var screen: GeneralScreen = game._general
	return screen._prompt.is_visible_in_tree() and screen._picking == task and whose in screen._prompt.text


func _lists_the_order(task: String) -> bool:
	return game._general._orders.is_visible_in_tree() and WarText.UNIT_TASKS[task] in game._general._orders.text


func _shows_the_relations(war: WarSession) -> bool:
	var relations := war.relations()
	return shows([relations.standing, relations.trust, relations.fear], game._general._relations)


## The companies whose newest Order is this one.
func _companies_ordered(war: WarSession, task: String) -> Array:
	return range(9).filter(func(unit: int) -> bool: return war.unit_orders(unit).back().task == task)


## The Staff sends a company, a battalion or the whole regiment its supplies first or last.
func _check_priorities(war: WarSession) -> void:
	var priorities := func() -> Array: return war.units().map(func(unit: Dictionary) -> String: return unit.priority)
	await press_key(KEY_6)
	await press_button("Supplies first")
	check(priorities.call() == ["normal", "normal", "normal", "normal", "normal", "high", "normal", "normal", "normal"], "one company gets its supplies first")
	await press_button("Battalions")
	await press_key(KEY_1)
	await press_button("Supplies last")
	check(priorities.call().slice(0, 3) == ["low", "low", "low"], "a battalion gets its supplies last")
	await press_button("Platoons")
	check(not offers("Supplies first"), "a platoon has no priority of its own")
	await press_button("Regiment")
	await press_button("As usual")
	check(priorities.call().all(func(priority: String) -> bool: return priority == "normal"), "the regiment goes back to normal")
	await press_button("Companies")


## However large the map is, the list of signs fits on it, and no line is left out.
func _check_the_signs() -> void:
	var map: SituationMap = root.find_children("*", "SituationMap", true, false)[0]
	for _turn in 20:
		var lines := randi_range(1, 60)
		var high := randf_range(60.0, 900.0)
		var room := MapSigns.key_size(lines, high)
		var rows := roundi((room.y - MapSigns.GAP * 2.0) / MapSigns.SAMPLE.y)
		var columns := roundi((room.x - MapSigns.GAP) / MapSigns.COLUMN)
		check(room.y <= high and rows * columns >= lines and rows * (columns - 1) < lines, "%d signs fit within %.0f" % [lines, high])
	for _turn in 2:
		var was := map._signs.button_pressed
		await press_key(KEY_F8)
		check(map._signs.button_pressed != was, "its key opens and closes it")
		check(map.key().has_area() != was, "and it covers the map only while it is open")
		check(Rect2(Vector2.ZERO, map.size).encloses(map.key()), "the list of signs is on the map")


	await _check_signs_far_away()


## The engine can't fill a shape whose corners are so far out that they fall together.
func _check_signs_far_away() -> void:
	var errors := Errors.new()
	var map := Control.new()
	map.size = Vector2(1200.0, 700.0)
	root.add_child(map)
	map.draw.connect(func() -> void:
		for _try in 200:
			var at := Vector2(randfn(0.0, 1.0), randfn(0.0, 1.0)) * pow(10.0, randf_range(1.0, 7.0))
			MapSigns.truck(map, at)
			MapSigns.train(map, at, randf() < 0.5)
			MapSigns.station(map, at)
			MapSigns.depot(map, at)
			MapSigns.fort(map, at)
			MapSigns.airfield(map, at, "finns")
			MapSigns.aircraft(map, at, WarText.AIR_MISSIONS.keys().pick_random())
		errors.has_drawn = true)
	OS.add_logger(errors)
	await frames(3)
	OS.remove_logger(errors)
	check(errors.has_drawn and errors.count == 0, "signs are drawn without errors wherever they are (%d)" % errors.count)
	map.free()


class Errors:
	extends Logger
	var count := 0
	var has_drawn := false

	func _log_error(_function: String, _file: String, _line: int, _code: String, _rationale: String, _editor_notify: bool, _error_type: int, _script_backtraces: Array[ScriptBacktrace]) -> void:
		count += 1


## Without red and green, the grounds are easier to tell apart with the colors made for that.
func _check_the_colors() -> void:
	var was := MapColors.is_for_color_blind
	var apart: Dictionary[bool, float] = {}
	for on: bool in [true, false]:
		game._hud._color_blind.button_pressed = on
		var grounds := MapColors.WATERS.duplicate()
		grounds.append_array(["woods", "open", "swamp", "village"].map(MapColors.of))
		var closest := INF
		for one in grounds.size():
			for other in one:
				closest = minf(closest, _without_red_and_green(grounds[one]).distance_to(_without_red_and_green(grounds[other])))
		apart[on] = closest
		MapColors.is_for_color_blind = not on
		MapColors.remember()
		check(MapColors.is_for_color_blind == on, "the next game begins with the same choice")
	check(apart[true] > 2.0 * apart[false], "the other colors are much easier to tell apart (%.2f, not %.2f)" % [apart[true], apart[false]])
	game._hud._color_blind.button_pressed = was


## How light a color is and how blue or yellow, which is all that is left of it.
func _without_red_and_green(color: Color) -> Vector2:
	var yellow := (color.r + color.g) / 2.0
	return Vector2(color.get_luminance(), yellow - color.b)


func _check_zoom() -> void:
	var map: SituationMap = root.find_children("*", "SituationMap", true, false)[0]
	var fixed := map.spot(SUMMA)
	for _turn in 40:
		await _send_to_map(MOUSE_BUTTON_WHEEL_UP, fixed)
	check(is_equal_approx(map._ground.shown.size.x, 100.0), "the map zooms in to 100 m")
	check(map.spot(SUMMA).distance_to(fixed) < 1.0, "and keeps the place under the mouse where it is")
	for _turn in 40:
		await _send_to_map(MOUSE_BUTTON_WHEEL_DOWN, fixed)
	check(map._ground.shown.is_equal_approx(map._ground.bounds()), "and back out to all of it")


## Clicks the Situation Map where this place is drawn.
func click_map(place: Vector2i) -> void:
	var map: SituationMap = root.find_children("*", "SituationMap", true, false)[0]
	await _send_to_map(MOUSE_BUTTON_LEFT, map.spot(place))


func _send_to_map(button: MouseButton, at: Vector2) -> void:
	var map: SituationMap = root.find_children("*", "SituationMap", true, false)[0]
	await frames(2)
	var click := InputEventMouseButton.new()
	click.button_index = button
	click.pressed = true
	click.position = map.global_position + at
	click.global_position = click.position
	root.push_input(click, true)
	await frames(2)


func _is_at(platoons: Array[Vector2i], place: Vector2i) -> bool:
	return platoons.any(func(platoon: Vector2i) -> bool: return Vector2(platoon).distance_to(place) < 300.0)


## Whoever points at a truck or at sleds, wherever they are, reads which of them it is.
func _check_who_brings_supplies(map: SituationMap) -> void:
	var nobody: Array[Vector2i] = []
	map.show_supplies(nobody, nobody, nobody)
	var holds := true
	for _try in 50:
		var at := Vector2i(randi_range(0, 6000), randi_range(0, 6000))
		var before := map._get_tooltip(map.spot(at))
		if before != "":
			continue
		map.show_supplies(nobody, [at], nobody)
		var truck := map._get_tooltip(map.spot(at))
		map.show_supplies(nobody, nobody, [at])
		var sleds := map._get_tooltip(map.spot(at))
		holds = holds and truck.contains("truck") and sleds.contains("sleds") and not sleds.contains("truck")
		map.show_supplies(nobody, nobody, nobody)
	check(holds, "the map tells trucks from sleds")


## Whoever reads the Supply Report or points at a company learns that it is cut off, and by which place.
func _check_who_is_cut_off() -> void:
	var war: WarSession = game.war
	var screen: Variant = game._general
	var points: Array = war.strategic_points()
	var holds := true
	for unit in war.units().size():
		var by: Array[Vector2i] = [points.pick_random().at]
		var report := war.supply_report()
		report.cut_off = {unit: by}
		var told := WarText.supply_report(report)
		report.cut_off = {}
		holds = holds and told.contains(WarText.where(by[0])) and not WarText.supply_report(report).contains(WarText.where(by[0]))
		var known: Dictionary = war.units()[unit]
		var tooltips: Array[bool] = []
		for cut_off: Dictionary in [{}, {unit: by}]:
			screen._cut_off = cut_off
			tooltips.append(screen._company(unit, known).is_cut_off)
			holds = holds and screen._closed_places() == ([] as Array[Vector2i] if cut_off.is_empty() else by)
		holds = holds and tooltips == [false, true]
	screen._cut_off = war.supply_report().cut_off
	check(holds, "the General learns who is cut off, and by which place")


func _arrived() -> Array[Dictionary]:
	var arrived: Array[Dictionary] = []
	for unit in game.war.units().size():
		arrived.append_array(game.war.unit_reports(unit).filter(func(report: Dictionary) -> bool: return report.has_arrived))
	return arrived


func _is_from_a_patrol(report: Dictionary) -> bool:
	return report.read_claim == "patrol_saw_nobody"


## These don't slow time.
func _is_news(report: Dictionary) -> bool:
	return report.read_claim not in ["will_obey", "all_quiet"]


## Goes on, day after day and war after war, until a fight has broken a radio.
func _asks_for_a_radio() -> bool:
	if game.war.winner():
		game.start_war("general", false)
	elif game.war.ending():
		game.start_next_day()
	return game.war.units().any(_needs_a_radio)


func _needs_a_radio(unit: Dictionary) -> bool:
	return unit.radio_needs != ""
