extends "res://tests/playtest.gd"
## Commands a corps: what is known comes from Reports, and every Order gets an answer.

var _screen: CorpsScreen


func _init() -> void:
	randomize()
	war_seed = OS.get_environment("CORPS_SEED").to_int() if OS.has_environment("CORPS_SEED") else randi()


func play() -> void:
	print("Drawn from CORPS_SEED=", war_seed)
	_screen = game.get_node("CorpsScreen")
	await _start()
	await _check_every_corps()
	await _check_the_tabs()
	_check_the_news()
	_check_what_is_known()
	_check_the_enemy()
	_check_where_names_go()
	await _check_an_order_to_hold()
	await _check_orders_on_the_map()
	await _check_the_aircraft()
	await _check_the_airfields()
	await _check_a_move()
	await _check_the_repairs()
	await _check_a_request()
	await _check_a_removal()
	await _check_the_night()
	await _check_who_was_reported()
	await _check_a_save()
	await _check_other_posts()
	_check_the_words()


func _start() -> void:
	var divisions := WarSession.divisions()
	for division in divisions:
		if division.above.size() > 1:
			check(offers("%s General" % division.above[0].leads), "%s can be led from the start" % division.above[0].leads)
	var under_one := range(divisions.size()).filter(func(number: int) -> bool: return divisions[number].above.size() > 1)
	var chosen: Dictionary = divisions[under_one.pick_random()]
	await press_button(divisions.pick_random().name)
	await press_button("%s General" % chosen.above[0].leads)
	var war: WarSession = game.war
	check(war.is_corps_general() and _screen.visible, "the player starts as a Corps General")
	check(reads(chosen.above[0].name) and war.corps().name == chosen.above[0].leads, "of the corps that they chose")
	var its := divisions.filter(func(division: Dictionary) -> bool: return division.above[0].leads == war.corps().name)
	await press_button("Menu")
	for button: String in ["Causes", "Soldier"]:
		check(is_on_screen(button), "%s can be reached" % button)
	await press_button("Menu")
	check(war.corps().divisions.size() == its.size() and its.all(func(division: Dictionary) -> bool: return offers(division.name)), "with every division of it and no other")


func _check_every_corps() -> void:
	var war: WarSession = game.war
	var own: String = war.corps().name
	var others: Array = war.corps().every_corps.filter(func(one: Dictionary) -> bool: return one.name != own).map(func(one: Dictionary) -> String: return one.name)
	check(not others.is_empty(), "there is another corps")
	for corps: String in others + [own]:
		await press_button(corps)
		check(war.is_corps_general() and war.corps().name == corps and _screen.visible, "%s can be taken from the map" % corps)
		check(reads(war.corps().general.name), "with its general")
		await press_button(corps)
		check(war.corps().name == corps, "and is kept by another click")


func _check_the_tabs() -> void:
	var shown: Callable = func() -> Array: return _screen._desk._tabs.keys().filter(func(title: String) -> bool: return _screen._desk._tabs[title].is_visible_in_tree())
	var first: Array = shown.call()
	var seen := {}
	for _tab in _screen._desk._tabs:
		await press_key(KEY_N)
		await release_key(KEY_N)
		seen[shown.call()] = true
	check(seen.size() == _screen._desk._tabs.size() and seen.keys().all(func(titles: Array) -> bool: return titles.size() == 1), "N shows each tab by itself")
	check(shown.call() == first, "and then the first one again")


## Any numbers of Reports, one after another, on a desk that nobody else uses.
func _check_the_news() -> void:
	var holds := true
	for _try in 50:
		var screen := CanvasLayer.new()
		root.add_child(screen)
		var desk := Desk.new(screen)
		desk.add_tab(Desk.ORDERS)
		desk.add_tab(Desk.REPORTS)
		var badge: Label = desk._openers[Desk.REPORTS].get_child(0)
		var old := randi_range(0, 100)
		desk.count_the_news(Desk.REPORTS, old)
		holds = holds and badge.text.is_empty()
		var fresh := randi_range(1, 100)
		desk.count_the_news(Desk.REPORTS, old + fresh)
		holds = holds and badge.text == str(fresh)
		if randf() < 0.5:
			desk.show_tab(Desk.REPORTS)
			desk.show_tab(Desk.ORDERS)
		else:
			desk.forget_the_news()
			desk.count_the_news(Desk.REPORTS, randi_range(0, 100))
		holds = holds and badge.text.is_empty()
		holds = holds and _counts_a_list_that_forgets(desk, badge)
		screen.free()
	check(holds, "the tab counts what came in since the player looked at it, and nothing from before they took over")


## Each Report that comes in pushes an older one out.
func _counts_a_list_that_forgets(desk: Desk, badge: Label) -> bool:
	desk.forget_the_news()
	var keeps := randi_range(1, 20)
	var began := randi_range(-2_000_000_000, 2_000_000_000)
	var times := range(began, began + keeps)
	desk.count_the_arrivals(Desk.REPORTS, times)
	var unread := 0
	for _time in randi_range(1, 10):
		var fresh := randi_range(0, keeps)
		for _report in fresh:
			times.append(times[-1] + randi_range(1, 500))
		times = times.slice(-keeps)
		desk.count_the_arrivals(Desk.REPORTS, times)
		unread += fresh
	return badge.text == (str(unread) if unread else "")


func _check_what_is_known() -> void:
	var war: WarSession = game.war
	for division: Dictionary in war.corps().divisions:
		check(division.reports.size() == 1 and division.reports[0].men > 0, "the %s has written how it is" % division.name)
	for point: Dictionary in war.corps().points:
		check(_screen._map.is_finnish(point) == point.is_finnish, "%s begins with its own side" % point.name)
	check(not reads("Strategic Points. Longest wait"), "nobody tells the truth about the front")


## The name of a line goes where the line can be seen and no sign is on it, and a further sign leaves it no more
## room than before.
func _check_where_names_go() -> void:
	var room := Rect2(0.0, 0.0, 1000.0, 600.0)
	var is_right := true
	for _time in 200:
		var course := PackedVector2Array()
		for _corner in randi_range(2, 6):
			course.append(Vector2(randf_range(-400.0, 1400.0), randf_range(-300.0, 900.0)))
		var signs: Array[Rect2] = []
		var before := INF
		for _sign in 4:
			var seen := MapSigns._longest_part_in_sight(course, room, signs)
			for at in seen:
				is_right = is_right and room.has_point(at) and not signs.any(func(box: Rect2) -> bool: return box.has_point(at))
			is_right = is_right and seen.size() <= before
			before = seen.size()
			# The next sign is right where the name would go.
			if seen:
				signs.append(Rect2(seen[seen.size() / 2] - Vector2(20.0, 10.0), Vector2(40.0, 20.0)))
	check(is_right, "names of lines stay in sight and clear of signs")


func _check_an_order_to_hold() -> void:
	var war: WarSession = game.war
	var number := randi_range(0, war.corps().divisions.size() - 1)
	await press_key(KEY_1 + number as Key)
	var division: Dictionary = war.corps().divisions[number]
	check(reads(division.general.name), "its general is named")
	await press_button(division.lines[0].name)
	var last := mini(division.lines.size(), Ui.KEYS_IN_A_ROW.size()) - 1
	await press_key(KEY_H)
	await press_key(Ui.KEYS_IN_A_ROW[last])
	check(division.lines[last].name in war.corps().divisions[number].told.goal, "the keys give the same Order")
	check(reads("Your last Order") and reads(WarText.goal(war.corps().divisions[number].told)), "the screen shows what was ordered")
	await _hears_from(number, ["obeys", "puts_off", "refuses"])


## Waits until this division has written one of these.
func _hears_from(number: int, words: Array) -> void:
	var war: WarSession = game.war
	var from := war.unix_time()
	var has_written := func() -> bool:
		return war.corps().divisions[number].reports.any(func(report: Dictionary) -> bool: return report.word in words and report.written_at >= from)
	await fast_forward_until(has_written)
	war.set_paused(true)
	await frames(2)
	check(words.any(func(word: String) -> bool: return reads(WarText.WORDS[word])), "its general writes back")


func _check_orders_on_the_map() -> void:
	var war: WarSession = game.war
	var divisions: Array = war.corps().divisions
	_screen.choose(0)
	var point: Dictionary = war.corps().points.pick_random()
	await press_button("Attack")
	check(reads(CorpsScreen.PROMPTS["attack"] % divisions[0].name), "the player is asked where")
	_screen.pick(Vector2(point.at))
	await frames(2)
	check(war.corps().divisions[0].told.to == point.at, "an attack goes to the Strategic Point that was picked")
	var other: Dictionary = divisions[1]
	for button: String in ["Take over a line", "Wait in reserve"]:
		await press_button(button)
		_screen.pick(Vector2(other.reports[-1].at[0]))
		await frames(2)
		check(other.name in war.corps().divisions[0].told.goal, "%s is about the division that was picked" % button)
	await press_button("Attack")
	await press_key(KEY_ESCAPE)
	check(not reads(CorpsScreen.PROMPTS["attack"] % divisions[0].name), "Esc cancels")


## The corps sends its own aircraft, sees where they are, and answers its divisions.
func _check_the_aircraft() -> void:
	var war: WarSession = game.war
	game.war.set_paused(true)
	_screen._desk.show_tab(Desk.AIR)
	await fast_forward_until(func() -> bool: return posmod(war.unix_time(), 86400) in range(10 * 3600, 12 * 3600))
	war.set_paused(true)
	await frames(2)
	var air := war.corps_air()
	var told := _screen._air._fleets.find_children("*", "Label", true, false).map(func(label: Label) -> String: return label.text)
	for fleet: Dictionary in air.fleets:
		var row := [AirOverview.KINDS[fleet.aircraft], fleet.left, fleet.in_the_air, fleet.planned, fleet.can_fly, fleet.lost].map(func(it: Variant) -> String: return str(it))
		check("|".join(row) in "|".join(told), "the %s are counted" % fleet.aircraft)
	await _check_the_flying_weather()
	for mission: String in AirDesk.KEYS:
		var there: Array = air.fleets.filter(func(fleet: Dictionary) -> bool: return fleet.aircraft == WarText.FLOWN_BY[mission])
		check(_screen._air.buttons[mission].visible == not there.is_empty(), "only aircraft that the side has are offered")
		if there.is_empty():
			continue
		var its: Dictionary = there[0]
		check(_screen._air.buttons[mission].disabled == (its.left == 0), "only aircraft that are left are sent")
		if its.left > 0:
			await _check_a_plan(mission)
	await _check_the_reports()
	await _check_an_answer()
	var was_automatic := war.is_air_automatic()
	var everyone := war.leaders()
	await press_button(AirDesk.AUTOMATE)
	check(war.is_air_automatic() != was_automatic and war.leaders() == everyone, "aircraft are automated alone")
	await press_key(KEY_U)
	await release_key(KEY_U)
	check(war.is_air_automatic() == was_automatic, "and not any more")


## The player reads when it is good to fly, and chooses whether to hear of it.
func _check_the_flying_weather() -> void:
	var war: WarSession = game.war
	check(reads(WarText.flying_weather(war.flying_weather(), war.unix_time())), "the player reads when it is good to fly")
	for wants: bool in [not war.hears_of_flying_weather(), war.hears_of_flying_weather()]:
		_screen._air._tells.button_pressed = wants
		await frames(2)
		check(war.hears_of_flying_weather() == wants, "and chooses whether to hear of it")


## The key of an Air Mission and a click on the map open its plan. Whatever the player chooses there is what the
## corps sends or plans, and a plan can be called off.
func _check_a_plan(mission: String) -> void:
	var war: WarSession = game.war
	var key := OS.find_keycode_from_string(AirDesk.KEYS[mission])
	var point: Dictionary = war.corps().points.pick_random()
	if mission == "airfield_attack":
		point = IsthmusWalk.landmarks().filter(func(landmark: Dictionary) -> bool: return landmark.kind == "airfield" and landmark.side == "soviets").pick_random()
		point = {"at": Vector2i(point.at)}
	var planner := _screen._air._planner
	await press_key(key)
	await release_key(key)
	check(reads(AirDesk.PROMPTS[mission]), "the player is asked where")
	check(_screen._cover.visible == (mission == "interception"), "the map shows where fighters are in time while the player picks a place for them")
	if mission == "ship_attack":
		_screen.pick(Vector2(point.at))
		await frames(2)
		check(not planner.visible and _screen._picking == mission, "nobody is sent for a ship where none is")
		var ships := war.ships_in_sight()
		if ships.is_empty():
			await press_key(KEY_ESCAPE)
			await release_key(KEY_ESCAPE)
			return
		point = {"at": ships[0].goes_to}
		_screen.pick(ships[0].at)
	else:
		_screen.pick(Vector2(point.at))
	await frames(2)
	check(_screen._cover.visible == (mission == "interception"), "and as long as they are planned")
	if mission == "interception":
		_check_the_cover()
	check(planner.is_visible_in_tree() and planner.plan.mission == mission and planner.plan.at == point.at, "the plan is about the place that was picked")
	var choice: String = WarText.IN_BAD_WEATHER.keys().pick_random()
	if mission != "interception":
		await press_button(WarText.IN_BAD_WEATHER[choice])
		check(planner.plan.in_bad_weather == choice, "the player says what they do in bad weather")
	var is_later := randf() < 0.5
	if is_later:
		await press_button("Later")
		for _step in randi_range(1, 60):
			planner.go_at(planner.plan.over_at + [AirPlanner.DAY, -AirPlanner.DAY, AirPlanner.HALF_AN_HOUR, -AirPlanner.HALF_AN_HOUR].pick_random())
			check(planner.plan.over_at > war.unix_time(), "nobody is planned for the past")
	for number: Dictionary in [planner._aircraft, planner._escort]:
		var slider: HSlider = number.slider
		slider.value = randi_range(int(slider.min_value), int(slider.max_value))
	await frames(2)
	var plan := planner.plan.duplicate()
	var outlook := war.air_outlook(plan)
	check(plan.aircraft <= outlook.free and plan.escort <= outlook.free_escort, "nobody plans with more than are free")
	check(reads(WarText.air_outlook(mission, outlook)), "the player reads what to expect")
	if outlook.free == 0:
		check(planner._go.disabled, "nobody can go")
		await press_button("Cancel")
		return
	await press_button("Plan it" if is_later else "Send them")
	check(not _screen._cover.visible, "the map is clear again")
	check(war.corps_air().sent.has(plan), "what was planned is what is sent")
	await fast_forward_until(func() -> bool: return war.corps_air().sent.is_empty(), 60)
	war.set_paused(true)
	await frames(2)
	var air := war.corps_air()
	var order: Dictionary = air.orders.filter(func(one: Dictionary) -> bool: return one.mission == mission and one.at == point.at)[0]
	check(reads(WarText.air_order(order, war.corps().points)), "the player reads what was decided")
	var is_it := func(one: Dictionary) -> bool: return one.mission == mission and one.at == point.at
	var flights: Array = air.flights.filter(is_it)
	var planned: Array = air.planned.filter(is_it)
	check(flights.size() + planned.size() == (1 if order.refusal == "" else 0), "they set out or wait, or the Staff says why not")
	for flight: Dictionary in flights:
		check(reads(WarText.air_mission(flight, war.corps().points)), "the player sees what they do")
	for one: Dictionary in planned:
		check(reads(WarText.planned_mission(one, war.corps().points)), "the player sees what is planned")
		war.corps_calls_off_aircraft(one.id)
		await frames(2)
		check(not war.corps_air().planned.any(is_it), "and can call it off")


## What the planner says fits what the map shows: inside the line, and only there, the fighters are in time.
func _check_the_cover() -> void:
	var war: WarSession = game.war
	for cover in war.air_covers():
		check(WarText.cover(cover).contains(cover.name), "the map names %s" % cover.name)
	for station in war.air_stations().filter(func(one: Dictionary) -> bool: return one.aircraft == "fighters" and not one.has("to")):
		check(war.air_covers().any(func(cover: Dictionary) -> bool: return cover.name == station.at), "every airfield with fighters has its line")


## Aircraft that are sent to another airfield are on their way there for the time that the choice has named.
func _check_a_move() -> void:
	var war: WarSession = game.war
	war.set_paused(true)
	_screen._desk.show_tab(Desk.AIR)
	await frames(2)
	for station in war.air_stations():
		check(reads(WarText.air_station(station)), "the player reads where the %s are" % station.aircraft)
	var all := war.air_stations().filter(func(one: Dictionary) -> bool: return not one.can_go_to.is_empty())
	if all.is_empty():
		return
	var moved: Dictionary = all.pick_random()
	var number := randi_range(1, moved.can_go_to.size())
	var to: Dictionary = moved.can_go_to[number - 1]
	var choice: OptionButton = _screen._air._stations.find_children("*", "OptionButton", true, false)[all.find(moved)]
	check(to.name in choice.get_item_text(number) and WarText.how_long(to.takes) in choice.get_item_text(number), "the choice says where they go and how long that takes")
	var asked_at := war.unix_time()
	choice.item_selected.emit(number)
	var find := func() -> Dictionary:
		return war.air_stations().filter(func(one: Dictionary) -> bool: return one.division == moved.division and one.aircraft == moved.aircraft)[0]
	await fast_forward_until(func() -> bool: return find.call().has("to"), 60)
	war.set_paused(true)
	await frames(2)
	var now: Dictionary = find.call()
	check(now.to == to.name and now.ready_at >= asked_at + to.takes, "they move there, and it takes its time")
	check(reads(WarText.air_station(now)) and now.can_go_to.is_empty(), "and the player reads when they are ready")


## The player reads how each airfield is, and guns that are sent from one place are missing there. Early in the
## war, some corps have no guns but those of the airfields.
func _check_the_airfields() -> void:
	var war: WarSession = game.war
	war.set_paused(true)
	_screen._desk.show_tab(Desk.AIR)
	await frames(2)
	for field in war.airfields():
		check(reads(WarText.airfield(field)), "%s is on the list" % field.name)
	if war.corps_guns().is_empty():
		return
	var guns: Dictionary = war.corps_guns().pick_random()
	var to: Dictionary = war.airfields().pick_random()
	var at_divisions := _count_of(war.corps_guns(), guns.mm)
	var there := _count_of(to.guns, guns.mm)
	var choices := _screen._air._airfields.find_children("*", "OptionButton", true, false)
	var choice: OptionButton = choices[war.corps_guns().find(guns)]
	for item in choice.item_count:
		if to.name in choice.get_item_text(item):
			choice.item_selected.emit(item)
	await fast_forward_until(func() -> bool: return _count_of(war.corps_guns(), guns.mm) < at_divisions, 60)
	war.set_paused(true)
	await frames(2)
	var now: Dictionary = war.airfields().filter(func(field: Dictionary) -> bool: return field.number == to.number)[0]
	check(_count_of(now.guns, guns.mm) == there + guns.guns and reads(WarText.airfield(now)), "the guns are on their way to the airfield")
	check(_count_of(war.corps_guns(), guns.mm) == at_divisions - guns.guns, "and gone from where they were")


func _count_of(all: Array, mm: int) -> int:
	return all.filter(func(guns: Dictionary) -> bool: return guns.mm == mm).reduce(func(sum: int, guns: Dictionary) -> int: return sum + guns.guns, 0)


## Everything that is broken is on the list, and a press marks it on the map.
func _check_the_repairs() -> void:
	var war: WarSession = game.war
	_screen._desk.show_tab(Desk.OVERVIEW)
	await fast_forward_until(func() -> bool: return not war.repairs().is_empty())
	war.set_paused(true)
	await frames(2)
	var points: Array = war.corps().points
	for repair in war.repairs().slice(0, RepairList.NEWEST):
		var text := WarText.repair(repair, points, war.unix_time())
		check(offers(text), "a broken %s is on the list" % repair.what)
		await press_button(text)
		var spot: Vector2 = _screen._map.spot(repair.at)
		check(_screen._marker.is_visible_in_tree() and Rect2(Vector2.ZERO, _screen._map.size).has_point(spot), "and a press shows it on the map")


## Once aircraft are back, the player reads what each of their Air Missions did. The weather can keep all of them
## on the ground.
func _check_the_reports() -> void:
	var war: WarSession = game.war
	for _report in 20:
		_check_a_report(_any_report())
		_check_a_sea_fight()
	if war.corps_air().flights.is_empty():
		return
	await fast_forward_until(func() -> bool: return not war.corps_air().reports.is_empty())
	war.set_paused(true)
	await frames(2)
	for report: Dictionary in war.corps_air().reports.slice(0, AirReports.NEWEST):
		check(reads(WarText.air_report_title(report, war.corps().points)) and reads(WarText.air_report(report)), "the player reads what the %s did" % report.mission)


## What a mission could have done, with numbers that are all different. One cut is told without a number.
func _any_report() -> Dictionary:
	var numbers := range(2, 99)
	numbers.shuffle()
	var toll := func() -> Dictionary: return {"men": numbers.pop_back(), "trucks": numbers.pop_back(), "goods": float(numbers.pop_back()), "cuts": numbers.pop_back(), "aircraft": numbers.pop_back(), "craters": numbers.pop_back()}
	var told := {"finns": toll.call(), "soviets": toll.call(), "burns": randf() < 0.5, "places": numbers.pop_back(), "men": numbers.pop_back(), "tanks": numbers.pop_back(), "has_fought": true, "shot_down": numbers.pop_back(), "dropped": float(numbers.pop_back()), "reached": float(numbers.pop_back()), "taken": float(numbers.pop_back())}
	if randf() < 0.8:
		told.ship = {"name": "Marat", "hits": numbers.pop_back(), "near": numbers.pop_back(), "sank": randf() < 0.5}
	var sent: int = randi_range(1, 4)
	return {"mission": WarText.AIR_MISSIONS.keys().pick_random(), "sent": sent, "came_back": randi_range(0, sent), "escort_sent": 0, "escort_came_back": 0, "told": told}


## The player reads every number that the crews know, and none if nobody came back to tell.
func _check_a_report(report: Dictionary) -> void:
	var text := WarText.air_report(report)
	var told: Dictionary = report.told
	var numbers: Array = [told.men, told.tanks, told.places, told.shot_down]
	if WarText.FLOWN_BY[report.mission] == "bombers":
		numbers += told.finns.values() + told.soviets.values()
	if report.mission == "ship_attack" and told.has("ship"):
		numbers += [told.ship.hits, told.ship.near]
	numbers += [told.dropped, told.reached, told.taken]
	var words := _numbers_in(text)
	var reads_all := numbers.all(func(number: float) -> bool: return int(number) in words)
	check(reads_all if report.came_back else words.is_empty(), "the report of the %s says what is known" % report.mission)


func _numbers_in(text: String) -> Array:
	return RegEx.create_from_string("\\d+").search_all(text).map(func(found: RegExMatch) -> int: return int(found.get_string()))


## The player reads how a ship fought the coastal fort: every number of a fight that is over, or that goes on.
func _check_a_sea_fight() -> void:
	var numbers := range(2, 99)
	numbers.shuffle()
	var fight := {"name": "Marat", "sailed_at": 0, "ended_at": randi_range(0, 86400 * 90), "ended": ["goes_home", "is_driven_off", "sinks"].pick_random()}
	for what: String in ["shells", "silenced", "fort_shells", "fort_hits", "fort_near", "bomb_hits", "bombs_near"]:
		fight[what] = numbers.pop_back()
	var now := fight.merged({"is_firing": randf() < 0.5, "turns_back": randf() < 0.5, "left": numbers.pop_back() / 100.0})
	for text: String in [WarText.sea_fight(fight), WarText.ship_in_sight(now)]:
		var words := _numbers_in(text)
		for what: String in ["shells", "silenced", "fort_shells", "fort_hits", "fort_near", "bomb_hits", "bombs_near"]:
			check(fight[what] in words, "the %s of a sea fight are told" % what)


## A division that has asked gets what the player says.
func _check_an_answer() -> void:
	var war: WarSession = game.war
	await fast_forward_until(func() -> bool: return not war.corps_air().requests.is_empty())
	war.set_paused(true)
	await frames(2)
	var request: Dictionary = war.corps_air().requests[0]
	check(reads(WarText.air_request(request, war.corps().points)), "the player reads who wants what")
	await press_button("Refuse")
	check(request not in war.corps_air().requests, "and answers once")
	await fast_forward_until(func() -> bool: return war.corps_air().orders.any(func(order: Dictionary) -> bool: return order.refusal == "corps_refuses" and order.name == request.name and order.mission == request.mission), 60)


func _check_a_request() -> void:
	var war: WarSession = game.war
	await press_button("Ask the army for a division")
	check(war.corps().waits_for_an_answer, "the army is asked")
	await fast_forward_until(func() -> bool: return not war.corps().waits_for_an_answer)
	await frames(2)
	check(war.corps().answer != "" and reads(WarText.army_answer(war.corps())), "and answers")
	if war.corps().answer == "lends":
		check(war.corps().divisions.any(func(division: Dictionary) -> bool: return division.name == war.corps().lends), "a division that is lent is one of the corps")


func _check_a_removal() -> void:
	var war: WarSession = game.war
	_screen.choose(0)
	var before: String = war.corps().divisions[0].general.name
	await press_button("Remove the general")
	await press_button("Keep them")
	check(war.corps().divisions[0].general.name == before, "nobody is removed by accident")
	await press_button("Remove the general")
	await press_button("Remove them")
	await fast_forward_until(func() -> bool: return war.corps().divisions[0].general.name != before, 60)
	await frames(2)
	check(reads(war.corps().divisions[0].general.name), "someone else leads the division")


## The General of the Army writes in the evening, and the night passes by itself.
func _check_the_night() -> void:
	var war: WarSession = game.war
	await fast_forward_until(func() -> bool: return not war.corps().order.is_empty())
	await frames(2)
	check(reads(WarText.with_its_reason(war.corps().order)), "the Order from the army can be read")
	var day := war.unix_time() / 86400
	await fast_forward_until(func() -> bool: return war.unix_time() / 86400 > day)
	check(war.ending() == "" and not game.get_node("DayEnd").visible and war.is_corps_general(), "nobody stops the war at midnight")


func _check_the_enemy() -> void:
	var war: WarSession = game.war
	check(war.enemy_units().is_empty() and _screen._map._enemies.is_empty(), "nobody knows of any enemy before a Report")
	check_enemy_signs(_screen._map, func(units: Array[Dictionary]) -> void: _screen._map.shows_the_enemy(units, war.unix_time()), _screen._map.place)


## By now someone has told of the enemy. The map shows that and nothing else.
func _check_who_was_reported() -> void:
	var war: WarSession = game.war
	await fast_forward_until(func() -> bool: return not war.enemy_units().is_empty())
	war.set_paused(true)
	await frames(2)
	check(_screen._map._enemies == MapSigns.by_size(war.enemy_units()), "every enemy who was reported is on the map")


func _check_a_save() -> void:
	var war: WarSession = game.war
	game.save_path = "user://corps_general.json"
	war.set_paused(true)
	var saved := war.save()
	var corps := war.corps()
	await press_in_the_menu("Save")
	await press_in_the_menu("Load")
	war = game.war
	DirAccess.remove_absolute(game.save_path)
	check(war.save() == saved and war.corps() == corps, "the save holds everything on the desk")


func _check_other_posts() -> void:
	var war: WarSession = game.war
	for button: String in ["Division", "Corps", "Platoon", "Corps"]:
		await press_button(button)
		check(war.is_corps_general() == (button == "Corps") and war.corps().is_empty() != war.is_corps_general(), "%s changes the Post" % button)


func _check_the_words() -> void:
	var war: WarSession = game.war
	var corps := war.corps()
	for answer: String in ["lends", "nobody_is_free", "is_not_needed", "has_no_confidence"]:
		check(corps.army.name in WarText.army_answer(corps.merged({"answer": answer}, true)), "the army says %s in words" % answer)
