extends "res://tests/playtest.gd"
## Starts the war on the whole Isthmus in any division and any Post, goes over to others, marches, and saves it.

const POSTS: Dictionary[String, String] = {
	"Soldier": "soldier", "Squad Leader": "squad_leader", "Platoon Leader": "platoon_leader", "Division General": "general",
}
## How far a march in this check goes at most, in metres.
const MARCHES := 900.0


func play() -> void:
	var divisions := WarSession.divisions()
	for title in POSTS:
		await _start(divisions, title)
	await _check_the_divisions(divisions)
	await _check_the_weather()
	await _check_a_march()
	await _check_the_front()
	await _check_the_defenses(divisions)
	await _check_the_air()
	_check_the_news_of_who_commands()
	await _check_who_is_automatic()
	await _check_the_orders_from_above()
	await _check_a_save()
	await _check_the_end_of_the_day()


func _start(divisions: Array, title: String) -> void:
	var number := randi_range(0, divisions.size() - 1)
	var division: Dictionary = divisions[number]
	await press_button(division.name)
	check(reads("Led by %s" % division.general.name), "%s is led by its real general" % division.name)
	check(division.soviets.all(func(general: Dictionary) -> bool: return reads(general.name)), "and those who come at it are named")
	var stands_in_the_main_line: bool = randf() < 0.5 or division.covering_group == ""
	if division.covering_group:
		await press_button("In the %s line" % division.line if stands_in_the_main_line else "Before the %s line, in %s" % [division.line, division.covering_group])
	await press_button(title)
	var war: WarSession = game.war
	check(war.post() == POSTS[title] and war.division() == number and war.is_paused(), "a %s starts in the %s" % [title, division.name])
	check(reads("30 Nov 1939"), "on the day that the war began")
	if war.post() != "general":
		check(war.units()[war.own_platoon().x].covers != stands_in_the_main_line, "in the main line, or in the group that covers it")
		await _check_the_ground()
		var is_ordered := war.post() != "soldier"
		if is_ordered and war.post() == "platoon_leader":
			check(reads("Order from %s" % division.general.name), "the Order comes from the general who commands the platoon")
	game._choose_post()
	await frames(2)


## The ground is prepared in real time, while a frame here takes almost none.
func _check_the_ground() -> void:
	var land: IsthmusGround = game._battlefield._isthmus
	for _frame in 3000:
		if not land._pieces.is_empty():
			break
		OS.delay_msec(3)
		await process_frame
	check(not land._pieces.is_empty(), "the ground comes")
	var war: WarSession = game.war
	var place := Vector2(war.player_place())
	check(WarSession.place_under(war.player_spot()).distance_to(place) < 2.0, "the player is drawn where they are on the map")
	check(war.player_spot().length() < 8000.0, "and close to where everything is measured from")


## The player can be the general of every division, one after the other, and the war goes on meanwhile.
func _check_the_divisions(divisions: Array) -> void:
	await press_button("Division General")
	var war: WarSession = game.war
	var order := range(divisions.size())
	order.shuffle()
	for number: int in order:
		var time := war.unix_time()
		if number != war.division():
			await press_button(divisions[war.division()].name)
			await press_button(divisions[number].name)
		check(war.division() == number and war.is_general() and war.unix_time() - time <= 60, "the player goes over to the %s" % divisions[number].name)
		await press_button("Overview")
		check(reads("You are %s" % divisions[number].general.name), "and is its general")
		check(divisions[number].above.all(func(general: Dictionary) -> bool: return reads(general.name)), "those above him are named")
		await _check_the_groups(war)
		game.play_at(60)
		await frames(20)


## The player can read what the weather is and will be, and whom the ice bears. The map shows open water apart.
func _check_the_weather() -> void:
	var war: WarSession = game.war
	await frames(2)
	var cold := func(celsius: float) -> int: return absi(roundi(celsius))
	check(shows([cold.call(war.weather().temperature)], game._hud), "the temperature is at the top of the screen")
	var expected := war.forecast()
	await press_button("Overview")
	check(shows([cold.call(expected.lowest), cold.call(expected.highest)], root), "the general has the forecast")
	for water: Dictionary in war.ice():
		if water.has("days"):
			check(reads(WarText.days(water.days)), "and is told when %s freeze" % water.name)
	_check_the_ice_on_the_map(war.ice())
	for time in 20:
		var ice: Array[Dictionary] = []
		for water in randi_range(2, 6):
			ice.append({"bears": randi_range(0, 2)})
		IsthmusPicture.freeze(ice)
		_check_the_ice_on_the_map(ice)
	IsthmusPicture.freeze(war.ice())


## The more the ice bears, the paler it is. Open water is the darkest.
func _check_the_ice_on_the_map(ice: Array[Dictionary]) -> void:
	var waters := IsthmusPicture.waters
	for one in ice.size():
		for other in ice.size():
			var paler := signf(waters[one].get_luminance() - waters[other].get_luminance())
			check(paler == signf(ice[one].bears - ice[other].bears), "the map shows whom the ice bears")


## Every regiment gets Orders of its own, and so does the group that covers the main line.
func _check_the_groups(war: WarSession) -> void:
	await press_button("Orders")
	await press_button("Regiment")
	var groups := WarText.groups()
	var group := randi_range(0, groups.size() - 1)
	await press_key(KEY_1 + group as Key)
	check(reads(groups[group]), "%s can be chosen" % groups[group])
	check(offers("Defend"), "it takes Orders from the player")
	var orders := func() -> Array: return range(WarText.units.size()).map(func(unit: int) -> int: return war.unit_orders(unit).size())
	var before: Array = orders.call()
	await press_button("Defend")
	game.get_node("GeneralScreen")._pick(war.units()[WarText.companies_of(group)[0]].platoons[0])
	var after: Array = orders.call()
	var ordered := range(after.size()).filter(func(unit: int) -> bool: return after[unit] > before[unit])
	check(ordered == WarText.companies_of(group), "one Order goes to its companies and nobody else")


func _check_a_march() -> void:
	var war: WarSession = game.war
	for post: String in ["soldier", "squad_leader", "platoon_leader"]:
		game.take_post(post)
		if war.answer_given().is_empty() and post != "soldier":
			await press_button("Obey")
		var from := Vector2(war.player_place())
		var to := from + Vector2.from_angle(randf_range(-PI, PI)) * randf_range(200.0, MARCHES)
		await press_key(KEY_M)
		game.get_node("LeaderScreen")._map.place_pressed.emit(Vector2i(to))
		await frames(2)
		if war.marches_to().is_empty():
			check(war.is_fighting(), "only a fight keeps a %s from marching" % post)
			continue
		var goal := Vector2(war.marches_to()[0])
		var gets_closer := func() -> bool: return Vector2(war.player_place()).distance_to(goal) < from.distance_to(goal) * 0.5 or war.marches_to().is_empty()
		await fast_forward_until(gets_closer, 60)
		check(war.marches_to().is_empty() or Vector2(war.player_place()).distance_to(goal) < from.distance_to(goal), "a %s marches there" % post)
		await press_key(KEY_W)
		await frames(3)
		await release_key(KEY_W)
		check(war.marches_to().is_empty(), "and stops when they walk by themselves")


## The clock slows whenever a Strategic Point is lost anywhere on the front, and the player hears of it.
func _check_the_front() -> void:
	var war: WarSession = game.war
	game.take_post("general")
	var held := func() -> int: return war.strategic_points().filter(func(point: Dictionary) -> bool: return point.held_by == "finns").size()
	var all: int = held.call()
	await fast_forward_until(func() -> bool: return held.call() < all or war.ending() != "")
	if held.call() < all:
		check(war.speed() == 1 and reads("The Soviets have taken "), "a lost Strategic Point slows the clock and is told")
	check(reads("The Finns hold %d of %d Strategic Points" % [held.call(), war.strategic_points().size()]), "the screen shows how the front stands")
	var history := WarText.history(war)
	check(history.begins_with("Sector of the player\n") and " because of #" in history, "the history tells what led to what")
	check(not "{" in history, "in plain words")


## A general can have villages burnt anywhere, and hears why no gun fires or no bunker is built at a place.
func _check_the_defenses(divisions: Array) -> void:
	var war: WarSession = game.war
	game.take_post("general")
	var screen: GeneralScreen = game.get_node("GeneralScreen")
	var others := range(divisions.size()).filter(war.can_go_over_to)
	var with_a_fort := others.filter(func(number: int) -> bool:
		war.go_over_to(number)
		return not war.forts().is_empty())
	check(not with_a_fort.is_empty(), "the coastal forts can help some divisions")
	game.go_over_to(with_a_fort.pick_random())
	war.set_paused(true)
	await frames(2)
	var own: Vector2i = war.units().pick_random().platoons.filter(func(at: Variant) -> bool: return at != null)[0]
	await press_key(KEY_B)
	screen._pick(own)
	await frames(2)
	check(own in war.fieldworks().to_burn, "a village is burnt where the general says")
	var tasks: Dictionary[String, Callable] = {
		GeneralScreen.GUNS: war.guns_reach, GeneralScreen.FORT: war.a_fort_can_fire_at,
		GeneralScreen.BUNKER: war.can_build_a_bunker_at,
		GeneralScreen.MEND: war.can_mend_at,
	}
	var fort: Vector2i = war.forts()[0].at
	var left := func() -> int: return war.forts().reduce(func(all: int, one: Dictionary) -> int: return all + one.shells, 0)
	for task: String in tasks:
		for place: Vector2i in [own, fort + Vector2i(90_000, 90_000)]:
			var can_be_done: bool = tasks[task].call(place)
			var shells: int = left.call()
			screen.pick_a_place_for(task)
			screen._pick(place)
			await frames(2)
			check(reads(GeneralScreen.NOT_THERE[task]) != can_be_done, "the general is told when it can't be done there")
			check(screen._picking == ("" if can_be_done else task), "and may choose another place")
			check((left.call() < shells) == (can_be_done and task == GeneralScreen.FORT), "only a fort that fires uses shells")
			screen.pick_a_place_for("")


## The corps answers every request with a time or a reason, and aircraft that it sends fly over the place. Nobody
## asks twice a day for what they got.
func _check_the_air() -> void:
	var war: WarSession = game.war
	game.take_post("general")
	var screen: GeneralScreen = game.get_node("GeneralScreen")
	var keys: Dictionary[String, Key] = {GeneralScreen.STRIKE: KEY_T, GeneralScreen.FIGHTERS: KEY_V, GeneralScreen.SCOUTS: KEY_L}
	for mission: String in keys:
		var place: Vector2i = war.strategic_points().pick_random().at
		var fleet := func() -> Dictionary: return war.air_support().filter(func(one: Dictionary) -> bool: return one.mission == mission)[0]
		var before: Dictionary = fleet.call()
		var button: Button = screen._place_buttons[mission]
		check(button.text == WarText.aircraft_left(mission, before), "the general sees how many are left")
		if not before.can_be_asked_for or not WarText.can_set_out(before):
			check(button.disabled, "there is nothing to ask for")
			continue
		var its := func() -> Array: return war.air_answers().filter(func(answer: Dictionary) -> bool: return answer.mission == mission and answer.at == place)
		await press_key(keys[mission])
		screen._pick(place)
		await fast_forward_until(func() -> bool: return not its.call().is_empty(), 60)
		var answer: Dictionary = its.call()[-1]
		await frames(2)
		check(reads(WarText.air_answer(answer)), "and the general reads which")
		if answer.refusal:
			check(reads(WarText.NO_AIRCRAFT[answer.refusal]), "in plain words")
			continue
		check(answer.arrives_at > answer.answered_at, "aircraft need time to get there")
		await fast_forward_until(func() -> bool: return war.unix_time() >= answer.arrives_at, 60)
		var there := WarSession.drawn_at(place)
		check(not war.aircraft("finns", mission == GeneralScreen.STRIKE, there, 2500.0, INF).is_empty(), "aircraft fly over the place when they said")
		await check_the_sky(screen, screen._air_overview._tab, [war.own_corps()], war.strategic_points())
		check(not fleet.call().can_be_asked_for and button.disabled, "once a day is enough")
	# With whoever is in the air now, or nobody.
	await check_the_sky(screen, screen._air_overview._tab, [war.own_corps()], war.strategic_points())
	var was_automatic := war.is_air_automatic()
	var everyone := war.leaders()
	await press_key(KEY_U)
	check(war.is_air_automatic() != was_automatic and war.leaders() == everyone, "aircraft are automated alone")
	await release_key(KEY_U)
	await press_button(AirDesk.AUTOMATE)
	check(war.is_air_automatic() == was_automatic, "and not any more")


## Whatever changes about the player's division and those above it is told, and nothing else.
func _check_the_news_of_who_commands() -> void:
	var before: Array[Dictionary] = game.war.divisions_now()
	var own := randi_range(0, before.size() - 1)
	for is_the_general: bool in [false, true]:
		check(WarText.who_commands_now(before, before, own, is_the_general) == "", "nothing new is no news")
		for number in before.size():
			var now: Array[Dictionary] = before.duplicate(true)
			now[number].general.name = "Someone New"
			now[number].name = "New Division"
			var told := WarText.who_commands_now(before, now, own, is_the_general)
			check(("Someone New" in told and "New Division" in told) == (number == own), "a new general and name are told to their own division")
		var more: Array[Dictionary] = before.duplicate(true)
		more.append(before[own].merged({"name": "Late Division"}, true))
		check("Late Division" in WarText.who_commands_now(before, more, own, is_the_general), "everyone hears of a new division")


## Any Post can make anyone and every level automatic or manual, and sees where both are mixed.
func _check_who_is_automatic() -> void:
	var war: WarSession = game.war
	var screen: AutomationScreen = game._automation
	for post: String in ["platoon_leader", "general"]:
		game.take_post(post)
		await press_in_the_menu("Automation")
		check(screen.visible and war.is_paused(), "a %s sees who is automatic, while time stands still" % post)
		var leaders := war.leaders()
		var top := leaders.find_custom(func(leader: Dictionary) -> bool: return leader.above < 0)
		var levels := war.levels().keys()
		for state: String in ["manual", "automatic"]:
			var row: Control = screen._levels[leaders[top].level].mixed.get_parent()
			(row.get_child(0 if state == "automatic" else 2) as Button).pressed.emit()
			await frames(2)
			check(levels.all(func(level: String) -> bool: return war.levels()[level] == state), "whoever is at the top takes everyone below along")
			var number := randi_range(0, leaders.size() - 1)
			while leaders[number].level != "platoon":
				number = (number + 1) % leaders.size()
			war.automate(number, state != "automatic")
			screen._show_states()
			await frames(2)
			var above: int = leaders[number].above
			while above >= 0:
				check(war.who_is_automatic()[above] == "mixed" and screen._items[above].is_indeterminate(1), "everyone above someone different is mixed")
				above = leaders[above].above
			check(row.get_children().any(func(button: Button) -> bool: return button.text == "Mixed" and button.visible and button.button_pressed), "and the whole level shows it")
			check(war.levels().squad == "mixed", "also the levels below")
		war.automate_all(leaders[top].level, true)
		await press_key(KEY_F7)
		check(not screen.visible, "F7 closes it")


func _check_the_orders_from_above() -> void:
	var war: WarSession = game.war
	await fast_forward_until(func() -> bool: return not war.order_from_above().is_empty() or war.ending() != "")
	await frames(2)
	var order := war.order_from_above()
	check(not order.is_empty(), "an Order from above comes in on the first evening")
	check(reads("Order from %s" % order.from) and reads(order.reason), "the general reads who gave it, and why")
	check(order.from in war.own_forces().above.map(func(general: Dictionary) -> String: return general.name), "it comes from a general above them")
	check(war.lines().filter(func(line: Dictionary) -> bool: return line.is_held).size() == 1, "the map shows which line the division holds")
	for was_obeyed: bool in [false, true]:
		for went_well: bool in [false, true]:
			var told := WarText.judged(order.merged({"was_obeyed": was_obeyed, "went_well": went_well, "standing": randi_range(-20, 20)}))
			check(WarText.goal(order) in told and not "{" in told, "what became of an Order is told in plain words")


## With everyone automatic the nights pass by themselves, and a general who leads in person ends the day.
func _check_the_end_of_the_day() -> void:
	var war: WarSession = game.war
	var midnight := WarText.next_midnight(war.unix_time())
	await fast_forward_until(func() -> bool: return war.unix_time() > midnight or war.ending() != "")
	check(war.ending() == "" and not war.is_paused(), "with nobody at the controls the night passes by itself")
	war.automate_all(war.leaders().filter(func(leader: Dictionary) -> bool: return leader.above < 0)[0].level, false)
	await fast_forward_until(func() -> bool: return war.ending() != "")
	await frames(2)
	check(reads("Standing with the generals above you: "), "the day ends with what the generals above think")
	await press_button("On to %s" % WarText.date(WarText.next_midnight(war.unix_time())))
	check(war.ending() == "" and not war.order_from_above().is_empty(), "and the last Order still counts on the next one")
	var stations := war.supply_station()
	await press_button("Overview")
	check(stations.size() == 1 and reads(WarText.where(stations[0])), "the general reads where the division's supplies come in")
	await press_button("Reports")
	check(reads("Trains that came: %d." % war.supply_report().rail.came), "the Supply Report counts the trains")


func _check_a_save() -> void:
	var war: WarSession = game.war
	game.save_path = "user://many_sectors.json"
	war.set_paused(true)
	var time := war.unix_time()
	var saved := war.save()
	var division := war.division()
	await press_in_the_menu("Save")
	await press_in_the_menu("Load")
	war = game.war
	DirAccess.remove_absolute(game.save_path)
	check(war.unix_time() == time and war.division() == division and war.save() == saved, "the save holds the whole front")
	game.play_at(WarSession.speeds()[-1])
	await frames(30)
	check(war.unix_time() > time, "the war goes on")
