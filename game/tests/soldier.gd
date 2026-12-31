extends "res://tests/playtest.gd"
## Lives through a day in first person as a soldier, and takes a soldier's place from the General's map.


func play() -> void:
	await begin_in_summa("soldier")
	var war: WarSession = game.war
	var eyes: FirstPerson = game.get_node("FirstPerson")
	check(war.post() == "soldier" and eyes.is_current(), "a soldier sees through their own eyes")
	await frames(3)
	check(war.own_squad() >= 0, "in a squad")
	check(reads(WarText.squad_order(war.duty(), war.player_place())) and shows([war.duty().standing], game._leader._squads), "they read what their Squad Leader wants and thinks of them")
	check(not game._leader.waits_for_an_answer(), "no Order waits for an answer")
	var held := war.is_down(war.own_squad())
	await press_key(KEY_C)
	await press_key(KEY_N)
	check(war.is_down(war.own_squad()) == held and not game._leader.has_a_panel_open(), "the keys of a leader do nothing")
	var start := war.player_spot()
	war.set_paused(false)
	await press_key(KEY_W)
	await frames(60)
	await release_key(KEY_W)
	check(war.player_spot().distance_to(start) > 1.0, "W runs")
	await press_key(KEY_M)
	check(game._leader._map.is_visible_in_tree(), "M shows the platoon")
	await press_key(KEY_M)

	await press_key(KEY_TAB)
	check(war.post() == "general", "Tab goes on to the General")
	var own := war.own_platoon()
	var screen: GeneralScreen = game._general
	screen.show_level(GeneralScreen.Level.COMPANY)
	screen.choose(own.x)
	screen.show_level(GeneralScreen.Level.PLATOON)
	screen.choose(own.y)
	await frames(3)
	check(screen._leads.is_visible_in_tree(), "the General can become a soldier of a platoon")
	var rows: Array = screen._lead.filter(func(button: Button) -> bool: return button.get_meta("post") == "soldier" and not button.disabled)
	check(not rows.is_empty(), "of one of its squads")
	var squad: int = rows[-1].get_meta("squad")
	rows[-1].pressed.emit()
	await frames(3)
	check(war.post() == "soldier" and war.own_squad() == squad, "and is one then")

	await fast_forward_until(func() -> bool: return war.ending() != "")
	await frames(3)
	var roll_call := war.roll_call()
	check(shows([roll_call.jobs_done, roll_call.jobs_missed], game._day_end), "the day ends with what the soldier did")
	check(reads(DayEnd.SOLDIER_DEEDS[roll_call.deed]), "in words")
