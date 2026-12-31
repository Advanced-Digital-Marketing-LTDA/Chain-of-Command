extends "res://tests/playtest.gd"


var _last_seen: Array[Transform3D] = []


func play() -> void:
	await press_button("Platoon Leader")
	var war: WarSession = game.war
	check(reads("Supplies of your company: 220 rounds a man, food for 2.0 days"), "the leader knows what the company has")
	check(reads("Hold the tree line until another Order comes, so the companies"), "the day starts with an Order and its reason")
	await press_key(KEY_SPACE)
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
	var stopped := war.player_spot()
	await frames(30)
	check(war.player_spot().distance_to(stopped) < 0.2, "letting go stops")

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
	check(reads("Its leader: 55 of 100") and war.relations().trust == trusted - 2, "praise before a squad has done anything looks like favouring someone")
	await press_key(KEY_L)
	check(reads("You have had your say about this squad today.") and war.squad_leader(2).standing == 55, "a squad leader is judged once a day")

	await fast_forward_until(_is_attacked)
	check(war.speed() == 1, "an attack slows time")
	# Not every attack comes with tanks, so this goes on in the first war where one does.
	for _another in 60:
		if not war.tank_transforms(false).is_empty():
			break
		game.start_war("platoon_leader", true)
		war = game.war
		await frames(2)
		# The message about the last attack can still be on the screen.
		await fast_forward_until(func() -> bool: return _is_attacked() and _sees_attackers() or war.ending() != "")
		await press_key(KEY_3)
	check(war.unix_time() % 86400 != 0 and not war.tank_transforms(false).is_empty(), "Soviets from the sector attack with tanks")
	await frames(2)
	var hulls := func(turret: bool) -> int: return [false, true].reduce(func(sum: int, medium: bool) -> int: return sum + game._battlefield._tanks[[medium, turret, false]].multimesh.instance_count, 0)
	check(hulls.call(false) >= war.tank_transforms(false).size() and hulls.call(true) == hulls.call(false), "the tanks are drawn with their turrets")
	await _orders_with(KEY_C)
	check(war.is_down(2) and not war.is_down(0), "C has only the chosen squad keep down")
	var feels := func(squad: int) -> bool: return war.squad_moods()[squad] == "" or reads(", %s, %s" % [war.squad_seasonings()[squad], war.squad_moods()[squad]])
	var you := war.player_state()
	check(range(4).all(feels) and reads("You: %s, %s" % [you.seasoning, you.mood]), "the list says how the squads feel and what they have been through")
	check(reads("keeping down"), "the list says who keeps down")
	check(reads("Squad 4: ") and not reads("Reserve: ") and reads("With you: "), "the list has all four squads, the sergeant and the runners")
	await press_key(KEY_6)
	await _orders_with(KEY_C)
	check(range(4).all(func(squad: int) -> bool: return war.is_down(squad)), "C has every chosen squad keep down")
	await _orders_with(KEY_C)
	check(not war.is_down(0) and not war.is_down(2), "C again has them open fire")
	check(reads("Your charges against tanks: 3"), "the charges are shown")
	# Not every tank gets this far, so this goes on in the first war where one does.
	for _another in 60:
		await fast_forward_until(func() -> bool: return _can_hunt_a_tank() or _nobody_can_hunt() or war.ending() != "" or (war.tank_transforms(false).is_empty() and not _is_attacked()), 10)
		if _can_hunt_a_tank():
			break
		game.start_war("platoon_leader", true)
		war = game.war
		await frames(2)
		await fast_forward_until(func() -> bool: return _is_attacked() and _sees_attackers() or war.ending() != "")
	check(_can_hunt_a_tank(), "a tank comes close to a squad with charges")
	game.play_at(1)
	# The squad closest to it that has charges.
	var tank := war.tank_transforms(false)[0].origin
	var ready := range(4).filter(_can_send_two)
	var away := func(squad: int) -> float: return war.squad_transforms(squad).map(func(man: Transform3D) -> float: return man.origin.distance_to(tank)).min()
	ready.sort_custom(func(one: int, other: int) -> bool: return away.call(one) < away.call(other))
	var hunters: int = ready[0]
	var before := war.squad_transforms(hunters)
	await press_key(KEY_G)
	await fast_forward_until(func() -> bool: return _have_gone(hunters, before) >= 2, 1)
	check(_have_gone(hunters, before) == 2, "G sends two men after the tank")
	check(reads("WASD  run"), "the keys are listed")
	check(not reads("Your company"), "the map stays closed")
	await press_key(KEY_M)
	check(reads("Your company"), "M opens the map")
	check(reads("Click a place to march there"), "the map can be clicked")
	await press_key(KEY_M)
	check(not reads("Your company"), "M closes it again")
	await press_key(KEY_H)
	check(not reads("WASD  run"), "H hides the keys")
	await fast_forward_until(func() -> bool: return war.soviet_losses() > 0)
	check(not war.fighter_transforms("soviets", true).is_empty(), "the platoon fights back")
	await _listen_to_the_fight()
	_look_for_soviets_in_the_dark()

	# An Order that has arrived in the meantime comes first.
	if game.get_node("LeaderScreen").waits_for_an_answer():
		await press_button("Obey")
	var lied := false
	var platoon := war.own_platoon()
	if not war.player_has_fallen():
		await press_key(KEY_N)
		for claim: String in ["We are holding", "We are pulling back", "We need help", "We need supplies. Send us ours first"]:
			check(offers(claim), "a Report can say: " + claim)
		check(not offers("The reserve is here"), "only the platoon itself reports the reserve")
		var losses := war.losses()
		await press_button("More")
		await press_button("More")
		await press_button("Fewer")
		check(reads("Losses to write: %d.  The truth: %d." % [losses + 1, losses]), "the losses can be a lie")
		var written := war.reports().size()
		await press_button("We need help")
		check(war.reports().size() == written + 1, "N sends a Report")
		check(war.reports()[-1].written_losses == losses + 1 and war.reports()[-1].is_lie, "the lie is in it")
		lied = true
	await fast_forward_until(_over_or_ordered)
	if war.ending() == "":
		check(war.is_paused() and reads("written at"), "a new Order stops time")
		await press_button("Obey")
		await fast_forward_until(_is_over)
	await frames(2)
	check(war.is_paused() and reads("The General read"), "the day ends with what the General read")
	check(reads("Soviet tanks destroyed: %d." % war.tanks_destroyed()), "the tanks are counted")
	check(reads(game.get_node("DayEnd").RESULTS[war.ending()]), "the result is shown")
	# Whoever has taken a fallen player's place answers only for what they did themselves.
	lied = lied and war.own_platoon() == platoon
	check(reads("False Reports: 1.") == lied, "the Roll Call exposes the lie")
	await _fill_the_table_of_reports()
	var over := war.save()
	var trust: int = clampi(war.relations().trust + war.verdict().trust, 0, 100)
	if war.player_has_fallen():
		trust = 0
	else:
		check(reads("Trust of your squads: %d" % trust), "the day ends with what the squads think")
	await press_button("On to 18 December")
	check(war.ending() == "" and war.is_paused() and reads("18 December 1939"), "the next day begins with an Order")
	check(reads("What people say about the Branch General: "), "the Order tells about the Branch General")
	await press_button("Obey")
	check(reads("Trust of your squads: %d of 100" % trust), "the squads remember the day before")
	war.load(over)
	game.start_next_day()
	check(war.relations().trust == trust, "a saved War remembers it too")
	war.load(over)
	game._begin()
	await press_button("Start a new war")
	check(game.war == null and reads("Choose your Post"), "a new war can be started")


## Squads that are afraid hesitate before they do what they are told.
func _orders_with(key: Key) -> void:
	await press_key(key)
	await fast_forward_until(func() -> bool: return not range(4).any(game.war.hesitates), 1)
	await frames(2)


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
	var on_the_way := sounds._under_way.filter(func(sound: Dictionary) -> bool: return sound["name"] in ["rifle", "burst"]).size()
	check(fired > 0 and heard > 0 and heard + on_the_way <= fired, "the shots of the fight are heard, none of them twice (%d of %d)" % [heard, fired])
	(game.get_node("Hud").get_node("%Sound") as Button).button_pressed = false
	check(AudioServer.is_bus_mute(0), "the Sound button turns all sound off")
	(game.get_node("Hud").get_node("%Sound") as Button).button_pressed = true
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


## How many men of a squad have left their places.
func _have_gone(squad: int, before: Array[Transform3D]) -> int:
	var now: Array[Transform3D] = game.war.squad_transforms(squad)
	return range(mini(before.size(), now.size())).filter(func(man: int) -> bool: return before[man].origin.distance_to(now[man].origin) > 1.0).size()


func _has_a_tank_close() -> bool:
	return game.war.tank_transforms(false).any(func(tank: Transform3D) -> bool: return Vector2(tank.origin.x, tank.origin.z).distance_to(game.war.player_spot()) < 60.0)


func _can_hunt_a_tank() -> bool:
	return _has_a_tank_close() and range(4).any(_can_send_two)


func _nobody_can_hunt() -> bool:
	return range(4).all(func(squad: int) -> bool: return game.war.cannot_hunt(squad) == "no_charge")


func _can_send_two(squad: int) -> bool:
	return game.war.cannot_hunt(squad).is_empty() and game.war.squad_transforms(squad).size() >= 2


## Every further Order is obeyed.
func _is_over() -> bool:
	if game.get_node("LeaderScreen").waits_for_an_answer():
		press_button("Obey")
	return game.war.ending() != ""


func _over_or_ordered() -> bool:
	return game.war.ending() != "" or game.war.answer_given() == ""


## Adds 40 more Reports, and checks that everything still fits on the screen.
func _fill_the_table_of_reports() -> void:
	var day_end: DayEnd = game.get_node("DayEnd")
	var many: Array[Dictionary] = []
	var report := {
		"written_at": 0, "written_claim": "need_engineers", "written_losses": 10,
		"arrives_at": 1, "read_claim": "need_engineers", "read_losses": 11, "has_arrived": true,
		"true_losses": 4, "is_lie": true, "is_lost": false, "mistake": "cut_wire", "written_enemies": {}, "read_enemies": {},
	}
	for _report in 40:
		many.append(report)
	day_end._add_reports(many)
	await frames(2)
	var panel: Control = day_end.get_child(0)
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
