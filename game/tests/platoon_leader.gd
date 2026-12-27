extends "res://tests/playtest.gd"


func play() -> void:
	await press_button("Platoon Leader")
	var war: WarSession = game.war
	check(reads("Hold the tree line until dark"), "the day starts with an Order")
	await press_key(KEY_SPACE)
	check(war.is_paused(), "time waits for an answer")
	await press_button("Obey")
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

	await fast_forward_until(func() -> bool: return reads(game.ALERTS["attack_began"]))
	check(war.speed() == 1, "an attack slows time")
	await fast_forward_until(func() -> bool: return war.soviet_losses() > 0)
	check(not war.fighter_transforms("soviets", true).is_empty(), "the platoon fights back")

	if not war.leader_has_fallen():
		await press_key(KEY_R)
		for claim: String in ["We are holding", "We are pulling back", "We need help"]:
			check(offers(claim), "a Report can say: " + claim)
		check(not offers("The reserve is here"), "only the platoon itself reports the reserve")
		await press_button("We need help")
		check(war.reports().size() == 1 and war.report_on_its_way(), "R sends a Report")
	await fast_forward_until(func() -> bool: return war.ending() != "")
	await frames(2)
	check(war.is_paused() and reads("The General read"), "the day ends with what the General read")
	check(reads(game.get_node("DayEnd").RESULTS[war.ending()]), "the result is shown")
	await _fill_the_table_of_reports()
	await press_button("Play another day")
	check(game.war == null and reads("Choose your Post"), "another day can be played")


## Adds 40 more Reports, and checks that everything still fits on the screen.
func _fill_the_table_of_reports() -> void:
	var day_end: DayEnd = game.get_node("DayEnd")
	var many: Array[Dictionary] = []
	var report := {
		"written_at": 0, "written_claim": "need_help", "written_losses": 10,
		"arrives_at": 1, "read_claim": "holding", "read_losses": 1, "has_arrived": true,
	}
	for _report in 40:
		many.append(report)
	day_end._add_reports(many)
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
