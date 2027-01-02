extends "res://tests/playtest.gd"


var _last_seen: Array[Transform3D] = []


func play() -> void:
	await begin_in_summa("platoon_leader")
	var war: WarSession = game.war
	await press_key(KEY_I)
	check(reads(WarText.supplies(war.own_supplies())), "the leader knows what the company has")
	check(reads(WarText.order(war.order())), "the day starts with an Order and its reason")
	await press_key(KEY_ENTER)
	check(war.is_paused(), "time waits for an answer")
	await press_button("Obey")
	check(war.reports()[0].written_claim == "will_obey", "the answer goes back as a Confirmation")
	check(war.answer_given() == "obey" and not war.is_paused(), "answering starts the day")

	var start := war.player_spot()
	await press_key(KEY_W)
	await frames(60)
	await release_key(KEY_W)
	var ran := war.player_spot() - start
	check(ran.x < -1.0 and absf(ran.x - ran.y) < 0.01, "W runs up the screen")
	await frames(30)
	var stopped := war.player_spot()
	await frames(30)
	check(war.player_spot().distance_to(stopped) < 0.01, "letting go stops")

	var others := war.squad_transforms(0)
	await press_key(KEY_3)
	await _right_click(Vector2(800.0, 300.0))
	await frames(120)
	# They may still spread out along their part of the trench.
	var strayed := func(man: int) -> bool: return war.squad_transforms(0)[man].origin.distance_to(others[man].origin) > 3.0
	check(not range(others.size()).any(strayed), "squads that aren't chosen stay")
	check(war.squad_transforms(2)[0].origin.distance_to(others[0].origin) > 1.0, "right click moves the chosen squad")

	await fast_forward_until(_stands_still, 60)
	game.play_at(1)
	var sent := war.squad_transforms(2)
	var watched: Vector2 = game._looks_at
	var zoomed: float = game._camera.size
	await press_key(KEY_UP)
	await frames(30)
	await release_key(KEY_UP)
	check(game._looks_at.distance_to(watched) > 5.0, "the arrow keys move the camera")
	await _scroll(MOUSE_BUTTON_WHEEL_DOWN)
	check(game._camera.size > zoomed, "the wheel zooms out")
	await frames(30)
	check(war.squad_transforms(2) == sent, "nobody goes anywhere because the player looks there")
	await press_key(KEY_V)
	await frames(2)
	check(game._looks_at.distance_to(watched) < 5.0, "V brings the camera back")
	var trusted: int = war.relations().trust
	await press_key(KEY_K)
	var standing: int = war.squad_leader(2).standing
	check(reads(WarText.squad_leader(war.squad_leader(2))) and war.relations().trust < trusted, "praise before a squad has done anything looks like favouring someone")
	var said: String = game._hud._message.text
	await press_key(KEY_L)
	check(game._hud._message.text != said and war.squad_leader(2).standing == standing, "a squad leader is judged once a day")

	await _orders_with(KEY_C)
	check(war.is_down(2) and not war.is_down(0), "C has only the chosen squad keep down")
	var list: Label = game._leader._squads
	var feels := func(squad: int) -> bool: return _is_in_one_line(list, [war.squad_seasonings()[squad], war.squad_moods()[squad]])
	var you := war.player_state()
	check(range(4).all(feels) and _is_in_one_line(list, [you.seasoning, you.mood]), "the list says how the squads feel and what they have been through")
	var has_its_strength := func(squad: int) -> bool: return _numbers_in(list).any(func(line: Array) -> bool: return line.slice(0, 2) == [squad + 1, war.squad_strengths()[squad]])
	check(range(4).all(has_its_strength) and list.is_visible_in_tree(), "the list says how strong they are")
	await press_key(KEY_6)
	await _orders_with(KEY_C)
	check(range(4).all(func(squad: int) -> bool: return war.is_down(squad)), "C has every chosen squad keep down")
	await _orders_with(KEY_C)
	check(not war.is_down(0) and not war.is_down(2), "C again has them open fire")

	await _lies_in_a_report()
	var platoon := war.own_platoon()

	await fast_forward_until(_is_attacked)
	check(war.speed() == 1, "an attack slows time")
	# Not every attack comes with tanks, and shells can leave too few men to send after them, so this goes on
	# in the first war with a tank and a squad that can send two and still trusts its leader enough to do so.
	for _another in 40:
		if not war.tank_transforms(false).is_empty() and war.relations().trust >= 30 and not _who_can_hunt().is_empty():
			break
		game.start_war("platoon_leader", true)
		war = game.war
		await frames(2)
		await press_button("Obey")
		await _lies_in_a_report()
		platoon = war.own_platoon()
		# The message about the last attack can still be on the screen.
		await fast_forward_until(func() -> bool: return _is_attacked() and _sees_attackers() or war.ending() != "")
		await press_key(KEY_6)
	check(war.unix_time() % 86400 != 0 and not war.tank_transforms(false).is_empty(), "Soviets from the sector attack with tanks")
	await frames(2)
	var hulls := func(turret: bool) -> int: return [false, true].reduce(func(sum: int, medium: bool) -> int: return sum + game._battlefield._tanks[[medium, turret, false]].multimesh.instance_count, 0)
	check(hulls.call(false) >= war.tank_transforms(false).size() and hulls.call(true) == hulls.call(false), "the tanks are drawn with their turrets")
	check(war.player_charges() > 0 and _numbers_in(game._leader._squads).has([war.player_charges()]), "the charges are shown")
	var squads := _who_can_hunt()
	await _orders_with(KEY_G)
	check(not squads.is_empty() and squads.all(func(squad: int) -> bool: return war.hunters(squad) > 0), "G sends men after the tank")
	await press_key(KEY_H)
	check(game._leader._keys.is_visible_in_tree(), "the keys are listed")
	check(not game._leader._map.is_visible_in_tree(), "the map stays closed")
	await press_key(KEY_M)
	check(game._leader._map.is_visible_in_tree(), "M opens the map")
	check(game._leader._map.picks_a_place, "the map can be clicked")
	await press_key(KEY_M)
	check(not game._leader._map.is_visible_in_tree(), "M closes it again")
	var panels := {KEY_H: [game._leader._keys_text, game._leader._keys_button], KEY_I: [game._leader._squads, game._leader._squads_button]}
	for key: Key in panels:
		var text: Label = panels[key][0]
		var opener: Button = panels[key][1]
		await press_key(key)
		check(not text.is_visible_in_tree() and opener.is_visible_in_tree(), "%s closes a panel" % OS.get_keycode_string(key))
		await press_button(opener.text)
		check(text.is_visible_in_tree(), "a click opens it")
		await press_button(opener.text)
		check(not text.is_visible_in_tree(), "and closes it")
		await press_key(key)
		check(text.is_visible_in_tree(), "and the key opens it again")
	await press_key(KEY_H)
	await _obeys_until(func() -> bool: return war.soviet_losses() > 0)
	check(not war.fighter_transforms("soviets", true).is_empty(), "the platoon fights back")
	await _listen_to_the_fight()
	_look_for_soviets_in_the_dark()

	# An Order that has arrived in the meantime comes first.
	if game.get_node("LeaderScreen").waits_for_an_answer():
		await press_button("Obey")
	await fast_forward_until(_over_or_ordered)
	if war.ending() == "":
		check(war.is_paused() and reads(WarText.order(war.order())), "a new Order stops time")
		await press_button("Obey")
		await _obeys_until(func() -> bool: return war.ending() != "")
	await frames(2)
	var read := war.reports().filter(func(report: Dictionary) -> bool: return report.has_arrived)
	var is_told := func(report: Dictionary) -> bool: return reads(WarText.unit_news(report.read_claim, report.read_losses, report.read_enemies))
	check(war.is_paused() and read.all(is_told), "the day ends with what the General read")
	check(shows([war.losses(), war.finns(), war.soviet_losses(), war.tanks_destroyed()], game._day_end), "the tanks are counted")
	check(reads(game.get_node("DayEnd").RESULTS[war.ending()]), "the result is shown")
	# Whoever has taken a fallen player's place answers only for what they did themselves.
	check((war.roll_call().lies > 0) == (war.own_platoon() == platoon), "the Roll Call exposes the lie")
	var faults := [war.roll_call().lies, war.roll_call().ignored_demands].filter(func(count: int) -> bool: return count > 0)
	check(_faults_shown() == faults, "and the player reads how many lies it exposed, and how many demands they left unanswered")
	await _fill_the_table_of_reports()
	var over := war.save()
	var trust: int = clampi(war.relations().trust + war.verdict().trust, 0, 100)
	if war.player_has_fallen():
		trust = 0
	else:
		check(shows([trust], game._day_end), "the day ends with what the squads think")
	await press_button("On to 18 December")
	check(war.ending() == "" and war.is_paused() and reads(WarText.short_date(war.unix_time())), "the next day begins with an Order")
	check(WarText.GENERALS[war.relations().harshness].any(reads), "the Order tells about the Branch General")
	await press_button("Obey")
	check(war.relations().trust == trust and shows([trust], game._leader._squads), "the squads remember the day before")
	war.load(over)
	game.start_next_day()
	check(war.relations().trust == trust, "a saved War remembers it too")
	war.load(over)
	game._begin()
	await press_button("Start a new war")
	check(game.war == null and game._post_choice.visible, "a new war can be started")


## The numbers in each line of this.
func _numbers_in(label: Label) -> Array:
	return Array(label.text.split("\n")).map(func(line: String) -> Array: return _number.search_all(line).map(func(found: RegExMatch) -> int: return int(found.get_string())))


## Whether some line of this has all of these words.
func _is_in_one_line(label: Label, words: Array) -> bool:
	return Array(label.text.split("\n")).any(func(line: String) -> bool: return words.all(func(word: String) -> bool: return word in line))


## Squads that are afraid hesitate before they do what they are told.
func _orders_with(key: Key) -> void:
	await press_key(key)
	await fast_forward_until(func() -> bool: return not range(4).any(game.war.hesitates), 1)
	await frames(2)


## Tells Headquarters of one more loss than there was.
func _lies_in_a_report() -> void:
	var war: WarSession = game.war
	await press_key(KEY_N)
	for claim: String in ["holding", "withdrawing", "need_help", "need_supplies"]:
		check(offers(WarText.CLAIMS[claim]), "a Report can say: " + claim)
	check(not offers(WarText.CLAIMS["reserve_arrived"]), "only the platoon itself reports the reserve")
	var losses := war.losses()
	await press_button("More")
	await press_button("More")
	await press_button("Fewer")
	check(shows([losses + 1, losses], game._leader._losses), "the losses can be a lie")
	var written := war.reports().size()
	await press_button("We need help")
	check(war.reports().size() == written + 1, "N sends a Report")
	check(war.reports()[-1].written_losses == losses + 1 and war.reports()[-1].is_lie, "the lie is in it")


## Plays until this holds. An Order that arrives in between stops time until it is answered.
func _obeys_until(done: Callable, speed := WarSession.speeds()[-1]) -> void:
	var obeys := func() -> bool:
		if game.get_node("LeaderScreen").waits_for_an_answer():
			press_button("Obey")
		return done.call()
	await fast_forward_until(obeys, speed)


## Each shot is heard once at normal speed, and none when time flies.
func _listen_to_the_fight() -> void:
	var sounds: Sounds = game._sounds
	var before := _shots_heard(sounds)
	var is_silent := true
	var flew := 0
	for _frame in 60:
		# An Order can arrive in between, and stops time.
		if game.get_node("LeaderScreen").waits_for_an_answer():
			await press_button("Obey")
			before = _shots_heard(sounds)
		game.play_at(60)
		await process_frame
		# Whatever needs the player slows time.
		if game.war.speed() == 60:
			flew += 1
			is_silent = is_silent and _shots_heard(sounds) == before
		before = _shots_heard(sounds)
	check(flew > 30 and is_silent, "nobody hears single shots while time flies (%d)" % flew)
	# Between two fights nobody shoots.
	await _obeys_until(func() -> bool: return _just_fired(game._battlefield.gunfire, 1.0 / 60.0) > 0, 10)
	# Those already on their way to the player were fired before, and sound now.
	before = _shots_heard(sounds) + _on_the_way(sounds)
	game.play_at(1)
	var fired := 0
	# A fight can begin every 5 seconds, and its shots need a moment to arrive.
	for _frame in 360:
		if game.get_node("LeaderScreen").waits_for_an_answer():
			await press_button("Obey")
			game.play_at(1)
		await process_frame
		fired += _just_fired(game._battlefield.gunfire, 1.0 / 60.0)
	game.toggle_pause()
	var heard := _shots_heard(sounds) - before
	check(fired > 0 and heard > 0 and heard + _on_the_way(sounds) <= fired, "the shots of the fight are heard, none of them twice (%d of %d)" % [heard, fired])
	game._hud._sound.button_pressed = false
	check(AudioServer.is_bus_mute(0), "the Sound button turns all sound off")
	game._hud._sound.button_pressed = true
	check(not AudioServer.is_bus_mute(0), "and on again")
	game.toggle_pause()


func _look_for_soviets_in_the_dark() -> void:
	var war: WarSession = game.war
	var at := war.player_spot()
	var seen := func(sight: float) -> int: return war.soviets_seen(at, 0.0, 600.0, sight).size() / Men.ROW
	var everyone := war.people("soviet", at, 0.0, 600.0).size() / Men.ROW
	check(seen.call(2000.0) == everyone, "every Soviet is drawn whom a Finn sees")
	check(seen.call(0.0) < everyone and seen.call(0.0) <= seen.call(Daylight.SEES_BY_NIGHT), "but not those who come unseen")
	var near_ones_agree := true
	for place: Vector3 in _places_of(war.people("soviet", at, 0.0, 1500.0)):
		var around := Vector2(place.x, place.z)
		var alone := war.soviets_seen(around, 0.0, 1.0, 400.0)
		var among_all := war.soviets_seen(around, 0.0, 1000.0, 400.0)
		var close_by := _places_of(among_all).filter(func(it: Vector3) -> bool: return Vector2(it.x, it.z).distance_to(around) < 1.0)
		near_ones_agree = near_ones_agree and _places_of(alone).size() == close_by.size()
	check(near_ones_agree, "a Soviet stays in sight however closely the player looks at him")


func _places_of(buffer: PackedFloat32Array) -> Array[Vector3]:
	var places: Array[Vector3] = []
	for row in range(0, buffer.size(), Men.ROW):
		places.append(Vector3(buffer[row + 3], buffer[row + 7], buffer[row + 11]))
	return places


func _shots_heard(sounds: Sounds) -> int:
	return sounds.heard.get("rifle", 0) + sounds.heard.get("burst", 0)


func _on_the_way(sounds: Sounds) -> int:
	return sounds._under_way.filter(func(sound: Dictionary) -> bool: return sound["name"] in ["rifle", "burst"]).size()


func _just_fired(shots: PackedFloat32Array, passed: float) -> int:
	var fired := 0
	for row in range(0, shots.size(), Gunfire.ROW):
		if int(shots[row + 7]) in [0, Gunfire.MACHINE_GUN] and shots[row + 6] < passed - 0.0001:
			fired += 1
	return fired


## Follows its Orders until then.
func _is_attacked() -> bool:
	if game.get_node("LeaderScreen").waits_for_an_answer():
		press_button("Obey")
		game.war.march(game.war.ordered_to())
	return reads(game.ALERTS["attack_began"])


func _sees_attackers() -> bool:
	return not game.war.fighter_transforms("soviets", false).is_empty()


## Whether the third squad has got to where it was sent.
func _stands_still() -> bool:
	var before := _last_seen
	_last_seen = game.war.squad_transforms(2)
	return before == _last_seen


## The squads that nobody has sent after a tank yet, with charges and more than enough men for it.
func _who_can_hunt() -> Array:
	var war: WarSession = game.war
	return range(4).filter(func(squad: int) -> bool: return war.cannot_hunt(squad).is_empty() and war.squad_strengths()[squad] >= 4 and war.hunters(squad) == 0)


func _over_or_ordered() -> bool:
	return game.war.ending() != "" or game.war.answer_given() == ""


## Adds 40 more Reports, and checks that everything still fits on the screen.
## The only number of each line that has just one and comes right after what the Roll Call says that the leader did.
func _faults_shown() -> Array:
	var end: DayEnd = game._day_end
	var told := end._stack.get_children().filter(func(it: Node) -> bool: return it is Label)
	var deed: String = end.DEEDS[game.war.roll_call().deed]
	var is_deed := func(it: Label) -> bool: return it.text.begins_with(deed)
	var shown := []
	for line: Label in told.slice(told.find_custom(is_deed) + 1):
		var numbers := _number.search_all(line.text)
		if numbers.size() != 1:
			break
		shown.append(int(numbers[0].get_string()))
	return shown


func _fill_the_table_of_reports() -> void:
	var day_end: DayEnd = game.get_node("DayEnd")
	var many: Array[Dictionary] = []
	var report := {
		"written_at": 0, "written_claim": "need_engineers", "written_losses": 10,
		"arrives_at": 1, "read_claim": "need_engineers", "read_losses": 11, "has_arrived": true,
		"true_losses": 4, "is_lie": true, "is_lost": false, "mistake": "cut_wire", "written_enemies": {}, "read_enemies": {},
		"passed_on": [],
	}
	for _report in 40:
		many.append(report)
	day_end._add_reports(many)
	await frames(2)
	var panel: Control = day_end._panel
	check(root.get_visible_rect().encloses(panel.get_global_rect()), "many Reports still fit on the screen")
	check(is_on_screen("Start a new war"), "the choices stay on the screen")


func _right_click(at: Vector2) -> void:
	Input.warp_mouse(at)
	var event := InputEventMouseButton.new()
	event.button_index = MOUSE_BUTTON_RIGHT
	event.position = at
	event.global_position = at
	event.pressed = true
	Input.parse_input_event(event)
	await frames(2)


func _scroll(button: MouseButton) -> void:
	var event := InputEventMouseButton.new()
	event.button_index = button
	event.position = Vector2(800.0, 300.0)
	event.global_position = event.position
	event.pressed = true
	Input.parse_input_event(event)
	await frames(2)
