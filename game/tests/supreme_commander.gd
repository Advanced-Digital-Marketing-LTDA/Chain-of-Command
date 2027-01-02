extends "res://tests/playtest.gd"
## Commands the whole border: objectives go to whoever was chosen, every corps answers, and men, Supply and
## aircraft go where they are sent.

const DAY := 86400

var _screen: SupremeScreen


func _init() -> void:
	randomize()
	war_seed = OS.get_environment("SUPREME_SEED").to_int() if OS.has_environment("SUPREME_SEED") else randi()


func play() -> void:
	print("Drawn from SUPREME_SEED=", war_seed)
	_screen = game.get_node("SupremeScreen")
	await _start()
	_check_the_enemy()
	await _check_an_attack()
	await _check_a_dated_objective()
	await _check_a_line()
	await _check_the_shares()
	await _check_the_aircraft()
	await _check_a_removal()
	await _check_a_save()
	await _check_other_posts()


func _start() -> void:
	await press_button("Supreme Commander")
	var war: WarSession = game.war
	var supreme := war.supreme()
	check(war.is_supreme_commander() and _screen.visible, "the player starts as the Supreme Commander")
	var corps := {}
	for division: Dictionary in WarSession.divisions():
		if division.above.size() > 1:
			corps[division.above[0].leads] = true
	check(supreme.corps.size() == corps.size() and supreme.corps.all(func(one: Dictionary) -> bool: return one.name in corps and offers(one.name)), "every corps on the border can be chosen")
	for one: Dictionary in supreme.corps:
		check(one.reports.size() == 1 and one.reports[0].men > 0, "the %s has written how it is" % one.name)
	check(SupremeScreen.PARTS.keys() == supreme.parts.map(func(part: Dictionary) -> String: return part.name), "every part of the border has its share")
	check(SupremeScreen.SHARES.size() * 6 == _shares().reduce(func(sum: int, it: OptionButton) -> int: return sum + it.item_count, 0), "and the shares can be reached")
	check(_shares().all(func(it: OptionButton) -> bool: return root.get_visible_rect().encloses(it.get_global_rect())), "on the screen")


func _shares() -> Array:
	return _screen._shares.find_children("*", "OptionButton", true, false)


func _objective(id: int) -> Dictionary:
	var its: Array = game.war.supreme().objectives.filter(func(one: Dictionary) -> bool: return one.id == id)
	return its[0] if its else {}


func _names(objective: Dictionary) -> Array:
	var names: Array = objective.corps.map(func(one: Dictionary) -> String: return one.name)
	names.sort()
	return names


## Waits until every corps has written about it.
func _wait_for_answers(id: int) -> void:
	await fast_forward_until(func() -> bool: return _objective(id).corps.all(func(one: Dictionary) -> bool: return "word" in one))
	game.war.set_paused(true)
	await frames(2)
	for corps: Dictionary in _objective(id).corps:
		check(reads("%s: %s" % [corps.name, WarText.on_an_objective(corps)]), "the player reads what the %s does" % corps.name)


func _check_an_attack() -> void:
	var war: WarSession = game.war
	var of := func(is_finnish: bool) -> Dictionary: return war.supreme().points.filter(func(one: Dictionary) -> bool: return one.is_finnish == is_finnish).pick_random()
	await press_button("Take a place")
	check(reads(SupremeScreen.PROMPTS["attack"]), "the player is asked where")
	_screen.pick(Vector2(of.call(true).at))
	await frames(2)
	check(war.supreme().objectives.is_empty(), "nobody attacks their own side")
	var point: Dictionary = of.call(false)
	_screen.pick(Vector2(point.at))
	await frames(2)
	var marked: Dictionary = war.supreme().objectives[-1]
	var can := Array(point.corps)
	can.sort()
	check(marked.to == point.at and "from" not in marked and _names(marked) == can, "without a choice, every corps that can get there goes after it")
	check(not reads(SupremeScreen.PROMPTS["attack"]), "nobody is asked again")
	await _wait_for_answers(marked.id)


func _check_a_dated_objective() -> void:
	var war: WarSession = game.war
	var supreme := war.supreme()
	var number := randi_range(0, mini(supreme.corps.size(), Ui.KEYS_IN_A_ROW.size()) - 1)
	var corps: String = supreme.corps[number].name
	await press_key(Ui.KEYS_IN_A_ROW[number])
	await press_button("On these days")
	var from: int = supreme.today + randi_range(1, 3)
	var until := from + randi_range(0, 4)
	_screen.set_days(from, until)
	var elsewhere: Array = supreme.points.filter(func(one: Dictionary) -> bool: return corps not in one.corps)
	var there: Array = supreme.points.filter(func(one: Dictionary) -> bool: return corps in one.corps)
	await press_key(KEY_A)
	_screen.pick(Vector2(elsewhere.pick_random().at))
	await frames(2)
	check(war.supreme().objectives.size() == supreme.objectives.size(), "nobody is sent where they can't get")
	var point: Dictionary = there.pick_random()
	_screen.pick(Vector2(point.at))
	await frames(2)
	var marked: Dictionary = war.supreme().objectives[-1]
	check(marked.to == point.at and marked.from == from and marked.until == until and _names(marked) == [corps], "the days and the corps are those that were chosen")
	check(offers("%d. %s" % [marked.id, WarText.objective(marked, supreme.began_at)]) and WarText.date(supreme.began_at + until * DAY) in WarText.objective(marked, supreme.began_at), "the objective can be read with its days")
	_screen.change(marked.id)
	_screen.set_days(from, until + 1)
	await press_button("Keep the goal")
	check(_objective(marked.id).until == until + 1 and _objective(marked.id).to == point.at, "its days can be changed")
	await _wait_for_answers(marked.id)
	_screen.change(marked.id)
	await frames(2)
	await press_button("Call it off")
	check(_objective(marked.id).is_called_off, "and it can be called off")
	await fast_forward_until(func() -> bool: return _objective(marked.id).is_empty())
	war.set_paused(true)


func _check_a_line() -> void:
	var war: WarSession = game.war
	await press_button("As soon as they can")
	var number := randi_range(0, war.supreme().lines.size() - 1)
	_screen.choose_all()
	await press_key(KEY_H)
	_screen.press_number(number)
	await frames(2)
	var marked: Dictionary = war.supreme().objectives[-1]
	check(marked.line == number and marked.corps.size() == war.supreme().corps.size(), "every corps is to hold the line that was picked")
	await _wait_for_answers(marked.id)


func _check_the_shares() -> void:
	var war: WarSession = game.war
	for number in _shares().size():
		var choice: OptionButton = _shares()[number]
		var share := randi_range(1, SupremeScreen.SHARES.size() - 1)
		choice.select(share)
		choice.item_selected.emit(share)
		await frames(2)
		var part: Dictionary = war.supreme().parts[number % 3]
		check(part["men" if number < 3 else "supply"] == SupremeScreen.SHARES.keys()[share], "a part of the border gets the share that was chosen")


func _fleet(corps: String, aircraft: String) -> Dictionary:
	return game.war.aircraft_of(corps).filter(func(one: Dictionary) -> bool: return one.aircraft == aircraft)[0]


func _check_the_aircraft() -> void:
	var war: WarSession = game.war
	await fast_forward_until(func() -> bool: return not war.air_missions().is_empty() and not war.flights_in_the_air().is_empty())
	var supreme := war.supreme()
	var names: Array = supreme.corps.map(func(one: Dictionary) -> String: return one.name)
	await check_the_sky(_screen, _screen._air._tab, names + supreme.armies.map(func(one: Dictionary) -> String: return one.leads), supreme.points)
	var can: Array = []
	for corps: String in names:
		for aircraft: String in AirOverview.KINDS:
			_screen.choose_aircraft(corps, names[0] if corps != names[0] else names[1], aircraft, 1)
			if _screen._can_leave() > 0:
				can.append([_screen._leaves, _screen._goes_to, aircraft])
	var chosen: Array = can.pick_random()
	_screen.choose_aircraft(chosen[0], chosen[1], chosen[2], 1)
	await frames(2)
	await press_button("Send them")
	await fast_forward_until(func() -> bool: return not war.supreme().on_the_way.is_empty(), 60)
	war.set_paused(true)
	await frames(2)
	var flight: Dictionary = war.supreme().on_the_way[0]
	check(flight.to == chosen[1] and flight.aircraft == chosen[2] and flight.many == 1, "the aircraft are on their way")
	check(reads(WarText.clock(flight.arrives_at)), "and the player reads when they are there")
	_screen._desk.show_tab(Desk.ORDERS)


func _check_a_removal() -> void:
	var war: WarSession = game.war
	_screen._desk.show_tab(Desk.OVERVIEW)
	await frames(2)
	var before: Dictionary = war.supreme().corps.pick_random()
	var now := func() -> String: return war.supreme().corps.filter(func(one: Dictionary) -> bool: return one.name == before.name)[0].general.name
	await press_button("Remove %s" % before.general.name)
	await press_button("Keep them")
	check(now.call() == before.general.name, "nobody is removed by accident")
	await press_button("Remove %s" % before.general.name)
	await press_button("Remove them")
	await fast_forward_until(func() -> bool: return now.call() != before.general.name, 60)
	war.set_paused(true)
	await frames(2)
	check(reads(now.call()), "someone else leads the corps")
	_screen._desk.show_tab(Desk.ORDERS)


func _check_the_enemy() -> void:
	var war: WarSession = game.war
	check_enemy_signs(_screen._map, func(units: Array[Dictionary]) -> void: _screen._map.shows_the_enemy(units, war.unix_time()), _screen._map.place)


func _check_a_save() -> void:
	var war: WarSession = game.war
	game.save_path = "user://supreme_commander.json"
	war.set_paused(true)
	var saved := war.save()
	var supreme := war.supreme()
	await press_in_the_menu("Save")
	await press_in_the_menu("Load")
	war = game.war
	DirAccess.remove_absolute(game.save_path)
	check(war.save() == saved and war.supreme() == supreme, "the save holds everything on the desk")


func _check_other_posts() -> void:
	var war: WarSession = game.war
	var objectives: Array = war.supreme().objectives
	for button: String in ["Division", "Supreme", "Platoon", "Supreme"]:
		await press_button(button)
		check(war.is_supreme_commander() == (button == "Supreme") and war.supreme().is_empty() != war.is_supreme_commander(), "%s changes the Post" % button)
	check(war.supreme().objectives == objectives, "and the objectives stay")
