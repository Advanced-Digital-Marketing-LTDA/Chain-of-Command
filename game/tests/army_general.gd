extends "res://tests/playtest.gd"
## Commands an army: what is known comes from the corps, every Order gets an answer, and the divisions change
## hands.

var _screen: ArmyScreen


func _init() -> void:
	randomize()
	war_seed = OS.get_environment("ARMY_SEED").to_int() if OS.has_environment("ARMY_SEED") else randi()


func play() -> void:
	print("Drawn from ARMY_SEED=", war_seed)
	_screen = game.get_node("ArmyScreen")
	await _start()
	_check_what_is_known()
	_check_the_enemy()
	await _check_an_order_to_hold()
	await _check_an_attack()
	await _check_a_division_that_goes()
	await _check_the_main_effort()
	await _check_a_removal()
	await _check_the_night()
	await _check_who_was_reported()
	await _check_the_aircraft()
	await _check_a_save()
	await _check_other_posts()


func _start() -> void:
	await press_button("Army General")
	var war: WarSession = game.war
	var army := war.army()
	check(war.is_army_general() and _screen.visible, "the player starts as the General of the Army")
	var divisions := WarSession.divisions().filter(func(division: Dictionary) -> bool: return division.is_in_an_army)
	check(army.divisions.size() == divisions.size(), "with every division of the Isthmus")
	var corps := {}
	for division: Dictionary in divisions:
		if division.above.size() > 1:
			corps[division.above[0].leads] = true
	check(army.corps.size() == corps.size() and army.corps.all(func(one: Dictionary) -> bool: return one.name in corps and offers(one.name)), "and every corps can be chosen")
	check(is_on_screen("Nowhere"), "the main effort can be reached")


func _check_what_is_known() -> void:
	var army: Dictionary = game.war.army()
	for corps: Dictionary in army.corps:
		check(corps.reports.size() == 1 and corps.reports[0].men > 0, "the %s has written how it is" % corps.name)
		check(corps.lines.all(func(line: Dictionary) -> bool: return line.courses.size() == _divisions_of(corps.name).size() and line.names.size() == line.courses.size()), "each division of the %s has its part of every line" % corps.name)
	for point: Dictionary in army.points:
		check(_screen._map.is_finnish(point) == point.is_finnish, "%s begins with its own side" % point.name)
	check(not reads("Strategic Points. Longest wait"), "nobody tells the truth about the front")


func _divisions_of(corps: String) -> Array:
	return game.war.army().divisions.filter(func(division: Dictionary) -> bool: return division.corps == corps)


func _corps(name: String) -> Dictionary:
	return game.war.army().corps.filter(func(corps: Dictionary) -> bool: return corps.name == name)[0]


func _check_an_order_to_hold() -> void:
	var war: WarSession = game.war
	var number := randi_range(0, war.army().corps.size() - 1)
	await press_key(KEY_1 + number as Key)
	var corps: Dictionary = war.army().corps[number]
	check(reads(corps.general.name), "its general is named")
	var line := randi_range(0, mini(corps.lines.size(), Ui.KEYS_IN_A_ROW.size()) - 1)
	await press_key(KEY_H)
	await press_key(Ui.KEYS_IN_A_ROW[line])
	check(corps.lines[line].name in _corps(corps.name).told.goal, "the keys give the Order")
	check(reads("Your last Order") and reads(WarText.goal(_corps(corps.name).told)), "the screen shows what was ordered")
	var from := war.unix_time()
	var has_written := func() -> bool:
		return _corps(corps.name).reports.any(func(report: Dictionary) -> bool: return report.word in ["obeys", "puts_off", "refuses"] and report.written_at >= from)
	await fast_forward_until(has_written)
	war.set_paused(true)
	await frames(2)
	check(["obeys", "puts_off", "refuses"].any(func(word: String) -> bool: return reads(WarText.corps_word(word))), "its general writes back")


func _check_an_attack() -> void:
	var war: WarSession = game.war
	_screen.choose(0)
	var corps: Dictionary = war.army().corps[0]
	var point: Dictionary = war.army().points.pick_random()
	await press_button("Attack")
	check(reads(ArmyScreen.PROMPTS["attack"] % corps.name), "the player is asked where")
	_screen.pick(Vector2(point.at))
	await frames(2)
	check(_corps(corps.name).told.to == point.at, "an attack goes to the Strategic Point that was picked")
	await press_button("Attack")
	await press_key(KEY_ESCAPE)
	check(not reads(ArmyScreen.PROMPTS["attack"] % corps.name), "Esc cancels")


## Any division that may go somewhere else goes there after a while, and no corps is ever left without one.
func _check_a_division_that_goes() -> void:
	var war: WarSession = game.war
	var can_go: Array = war.army().divisions.filter(func(division: Dictionary) -> bool: return not division.can_go_to.is_empty())
	var division: Dictionary = can_go.pick_random()
	var to: String = Array(division.can_go_to).pick_random()
	if division.corps:
		_screen.choose(war.army().corps.find_custom(func(corps: Dictionary) -> bool: return corps.name == division.corps))
	await press_button(division.name)
	await press_button("To the %s" % to if to else "To your reserve")
	var now := func() -> Dictionary: return war.army().divisions.filter(func(other: Dictionary) -> bool: return other.number == division.number)[0]
	await fast_forward_until(func() -> bool: return "goes_to" in now.call() and now.call().goes_to == to, 60)
	await fast_forward_until(func() -> bool: return now.call().corps == to)
	war.set_paused(true)
	await frames(2)
	check("goes_to" not in now.call(), "the division has gone where it was sent")
	for corps: Dictionary in war.army().corps:
		var its := _divisions_of(corps.name)
		check(its.size() > 1 or its[0].can_go_to.is_empty(), "the last division of the %s stays" % corps.name)


func _check_the_main_effort() -> void:
	var war: WarSession = game.war
	var corps: Dictionary = war.army().corps.pick_random()
	for name: String in [corps.name, ""]:
		var button: Button = _screen._main_effort.get_children().filter(func(it: Node) -> bool: return it is Button and it.text == (name if name else "Nowhere"))[0]
		button.pressed.emit()
		await fast_forward_until(func() -> bool: return war.army().main_effort == name, 60)
		war.set_paused(true)
	check(war.army().main_effort == "", "the main effort goes where it is put, and away again")


func _check_a_removal() -> void:
	var war: WarSession = game.war
	_screen.choose(0)
	var corps: Dictionary = war.army().corps[0]
	await press_button("Remove the general")
	await press_button("Keep them")
	check(_corps(corps.name).general.name == corps.general.name, "nobody is removed by accident")
	await press_button("Remove the general")
	await press_button("Remove them")
	await fast_forward_until(func() -> bool: return _corps(corps.name).general.name != corps.general.name, 60)
	await frames(2)
	check(reads(_corps(corps.name).general.name), "someone else leads the corps")


## The Supreme Commander writes in the evening, and the night passes by itself.
func _check_the_night() -> void:
	var war: WarSession = game.war
	await fast_forward_until(func() -> bool: return not war.army().order.is_empty())
	await frames(2)
	check(reads(WarText.with_its_reason(war.army().order)), "the Order from above can be read")
	var day := war.unix_time() / 86400
	await fast_forward_until(func() -> bool: return war.unix_time() / 86400 > day)
	check(war.ending() == "" and not game.get_node("DayEnd").visible and war.is_army_general(), "nobody stops the war at midnight")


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
	game.save_path = "user://army_general.json"
	war.set_paused(true)
	var saved := war.save()
	var army := war.army()
	await press_in_the_menu("Save")
	await press_in_the_menu("Load")
	war = game.war
	DirAccess.remove_absolute(game.save_path)
	check(war.save() == saved and war.army() == army, "the save holds everything on the desk")


func _check_the_aircraft() -> void:
	var war: WarSession = game.war
	await fast_forward_until(func() -> bool: return not war.air_missions().is_empty() and not war.flights_in_the_air().is_empty())
	var army := war.army()
	var corps: Array = army.corps.map(func(one: Dictionary) -> String: return one.name)
	await check_the_sky(_screen, _screen._air._tab, corps + [army.name], army.points)


func _check_other_posts() -> void:
	var war: WarSession = game.war
	for button: String in ["Division", "Army", "Platoon", "Army"]:
		await press_button(button)
		check(war.is_army_general() == (button == "Army") and war.army().is_empty() != war.is_army_general(), "%s changes the Post" % button)
