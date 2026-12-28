extends "res://tests/playtest.gd"


func _init() -> void:
	# The Soviets attack the platoon with tanks on the first day.
	war_seed = 4


func play() -> void:
	await press_button("Platoon Leader")
	var war: WarSession = game.war
	check(reads("Hold the tree line until another Order comes, so the companies"), "the day starts with an Order and its reason")
	await press_key(KEY_SPACE)
	check(war.is_paused(), "time waits for an answer")
	await press_button("Obey")
	check(war.reports()[0].written_claim == "will_obey", "the answer goes back as a Confirmation")
	check(war.answer_given() == "obey" and not war.is_paused(), "answering starts the day")

	var start := war.leader_spot()
	await press_key(KEY_W)
	await frames(60)
	await release_key(KEY_W)
	var ran := war.leader_spot() - start
	check(ran.x < -1.0 and absf(ran.x - ran.y) < 0.01, "W runs up the screen")
	var stopped := war.leader_spot()
	await frames(30)
	check(war.leader_spot().distance_to(stopped) < 0.2, "letting go stops")

	var others := war.squad_transforms(0)
	await press_key(KEY_3)
	await _right_click(Vector2(800.0, 300.0))
	await frames(120)
	check(war.squad_transforms(0) == others, "squads that aren't chosen stay")
	check(war.squad_transforms(2)[0].origin.distance_to(others[0].origin) > 1.0, "right click moves the chosen squad")

	await fast_forward_until(_is_attacked)
	check(war.speed() == 1, "an attack slows time")
	check(war.unix_time() % 86400 != 0 and not war.tank_transforms(false).is_empty(), "Soviets from the sector attack with tanks")
	await frames(2)
	check((game.get_node("Battlefield/Tanks") as MultiMeshInstance3D).multimesh.instance_count == war.tank_transforms(false).size(), "the tanks are drawn")
	await press_key(KEY_C)
	check(war.is_down(2) and not war.is_down(0), "C has only the chosen squad keep down")
	check(reads("men, green, steady") and reads("You: green, "), "the list says how the squads feel and what they have been through")
	check(reads("keeping down"), "the list says who keeps down")
	await press_key(KEY_5)
	await press_key(KEY_C)
	check(war.is_down(0) and war.is_down(1) and war.is_down(2), "C has every chosen squad keep down")
	await press_key(KEY_C)
	check(not war.is_down(0) and not war.is_down(2), "C again has them open fire")
	check(reads("Your charges against tanks: 3"), "the charges are shown")
	var before := war.squad_transforms(0)
	await press_key(KEY_G)
	await frames(60)
	var gone := 0
	var now := war.squad_transforms(0)
	for man in mini(before.size(), now.size()):
		gone += int(before[man].origin.distance_to(now[man].origin) > 2.0)
	check(gone == 2, "G sends two men after the tank")
	check(reads("WASD  run"), "the keys are listed")
	check(not reads("What Headquarters has told you"), "the map stays closed")
	await press_key(KEY_M)
	check(reads("What Headquarters has told you"), "M opens the map")
	check(reads("Click a place to march there"), "the map can be clicked")
	await press_key(KEY_M)
	check(not reads("What Headquarters has told you"), "M closes it again")
	await press_key(KEY_H)
	check(not reads("WASD  run"), "H hides the keys")
	await fast_forward_until(func() -> bool: return war.soviet_losses() > 0)
	check(not war.fighter_transforms("soviets", true).is_empty(), "the platoon fights back")

	var lied := false
	if not war.leader_has_fallen():
		await press_key(KEY_R)
		for claim: String in ["We are holding", "We are pulling back", "We need help"]:
			check(offers(claim), "a Report can say: " + claim)
		check(not offers("The reserve is here"), "only the platoon itself reports the reserve")
		var losses := war.losses()
		await press_button("More")
		await press_button("More")
		await press_button("Fewer")
		check(reads("Losses to write: %d.  The truth: %d." % [losses + 1, losses]), "the losses can be a lie")
		var sent := war.reports().size()
		await press_button("We need help")
		check(war.reports().size() == sent + 1, "R sends a Report")
		check(war.reports()[-1].written_losses == losses + 1 and war.reports()[-1].is_lie, "the lie is in it")
		lied = true
	await fast_forward_until(_over_or_ordered)
	if war.ending() == "":
		check(war.is_paused() and reads("written at"), "a new Order stops time")
		await press_button("Obey")
		await fast_forward_until(func() -> bool: return war.ending() != "")
	await frames(2)
	check(war.is_paused() and reads("The General read"), "the day ends with what the General read")
	check(reads("Soviet tanks destroyed: %d." % war.tanks_destroyed()), "the tanks are counted")
	check(reads(game.get_node("DayEnd").RESULTS[war.ending()]), "the result is shown")
	check(reads("False Reports: 1.") == lied, "the Roll Call exposes the lie")
	await _fill_the_table_of_reports()
	var over := war.save()
	var trust: int = clampi(war.relations().trust + war.verdict().trust, 0, 100)
	if war.leader_has_fallen():
		trust = 50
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


## Follows its Orders until then.
func _is_attacked() -> bool:
	if game.get_node("LeaderScreen").waits_for_an_answer():
		press_button("Obey")
		game.war.march(game.war.ordered_to())
	return reads(game.ALERTS["attack_began"])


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
	day_end._add_reports(many, DayEnd.TALLEST_TABLE)
	await frames(2)
	var panel: Control = day_end.get_child(0)
	check(root.get_visible_rect().encloses(panel.get_global_rect()), "many Reports still fit on the screen")


func _right_click(at: Vector2) -> void:
	Input.warp_mouse(at)
	var event := InputEventMouseButton.new()
	event.button_index = MOUSE_BUTTON_RIGHT
	event.position = at
	event.global_position = at
	event.pressed = true
	Input.parse_input_event(event)
	await frames(2)
