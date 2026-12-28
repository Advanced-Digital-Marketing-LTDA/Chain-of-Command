extends "res://tests/playtest.gd"
## Fights in first person as a Squad Leader, becomes the leader of the platoon, and takes over someone else's.


func play() -> void:
	await press_button("Squad Leader")
	var war: WarSession = game.war
	var eyes: FirstPerson = game.get_node("FirstPerson")
	check(war.post() == "squad_leader" and eyes.is_current(), "a Squad Leader sees through their own eyes")
	check(reads("Order from the Platoon Leader, shouted at 00:00"), "the Platoon Leader shouts the first Order")
	await press_button("Obey")
	check(war.answer_given() == "obey" and not war.is_paused(), "answering starts the day")

	var heading := eyes.heading
	await _look(Vector2(-300.0, 0.0))
	check(angle_difference(heading, eyes.heading) > 0.3, "the mouse turns the player to the left")
	var start := war.player_spot()
	await press_key(KEY_W)
	await frames(60)
	await release_key(KEY_W)
	var ran := war.player_spot() - start
	check(ran.length() > 1.0 and ran.normalized().dot(eyes.way(Vector2.UP)) > 0.95, "W runs where the player looks")
	await frames(20)

	check(reads("5 of 5 rounds"), "the rifle holds five rounds")
	await _click(MOUSE_BUTTON_LEFT)
	check(war.rounds() == 4, "a click fires one of them")
	await _click(MOUSE_BUTTON_LEFT)
	check(war.rounds() == 4, "the bolt has to be worked before the next")
	while war.rounds() > 0:
		await frames(10)
		await _click(MOUSE_BUTTON_LEFT)
	check(reads("Loading"), "a new clip has to be loaded after five")
	await _until(func() -> bool: return war.rounds() == 5)
	check(war.rounds() == 5, "the clip fills the magazine")
	await _click(MOUSE_BUTTON_LEFT)
	await _until(func() -> bool: return war.seconds_until_ready() == 0.0)
	await press_key(KEY_R)
	check(reads("Loading") and war.seconds_until_ready() < 2.0, "R fills up single rounds")

	await _hold(MOUSE_BUTTON_RIGHT, true)
	check(eyes.over_the_sights and war.goes_astray(true) < war.goes_astray(false), "the right button brings up the sights, which shoot straighter")
	await _hold(MOUSE_BUTTON_RIGHT, false)
	check(not eyes.over_the_sights, "letting go lowers them")
	var astray := war.goes_astray(true)
	await press_key(KEY_X)
	await frames(10)
	check(war.crouches() and war.goes_astray(true) < astray, "crouching is steadier")
	await press_key(KEY_X)
	await press_key(KEY_B)
	await frames(60)
	check(eyes.fov < 15.0, "binoculars bring everything closer")
	var rounds := war.rounds()
	await _click(MOUSE_BUTTON_LEFT)
	check(war.rounds() == rounds, "nobody shoots through binoculars")
	await press_key(KEY_B)
	await frames(60)

	var others := war.squad_transforms(0)
	var own := war.own_squad()
	eyes.pitch = -0.05
	await frames(2)
	await press_key(KEY_Q)
	check(war.squad_transforms(0).size() == others.size(), "the other squads aren't theirs to command")
	await press_key(KEY_E)
	await _until(func() -> bool: return war.is_holding_fire(own))
	check(war.is_holding_fire(own) and reads("holding fire"), "E has the squad hold its fire")
	eyes.pitch = 1.0
	await frames(2)
	await press_key(KEY_T)
	check(reads("Look at the ground where your men should go."), "nobody is sent into the sky")

	await press_key(KEY_M)
	var map: SituationMap = game.get_node("LeaderScreen")._map
	check(reads("Your platoon") and map._marks.size() == 3, "the map shows the Platoon Leader and the two other squads")
	check(map._enemies.is_empty() and map._points.is_empty(), "and nothing else")
	await press_key(KEY_M)

	await press_key(KEY_N)
	await press_button("More")
	var losses := war.squad_losses()
	await press_button("We are holding")
	check(war.reports()[-1].is_lie and war.reports()[-1].written_losses == losses + 1, "a Report to the Platoon Leader can be a lie")

	await press_key(KEY_TAB)
	check(war.post() == "general", "Tab goes on to the General")
	var time := war.unix_time()
	await press_key(KEY_TAB)
	check(war.post() == "platoon_leader" and war.unix_time() == time, "and then to the Platoon Leader")
	await _answer()
	check(not eyes.is_current(), "who sees the platoon from above")
	var small: SituationMap = game.get_node("LeaderScreen")._small_map
	await frames(2)
	check(small._marks.size() == 1 and small._marks[0].platoons.size() == war.units()[war.own_platoon().x].platoons.size() - 1, "their map shows the rest of the company")
	check(small._enemies.is_empty() and small._points.is_empty(), "and nothing else either")
	await press_key(KEY_P)
	check(eyes.is_current() and war.post() == "platoon_leader", "P goes to their own eyes")
	await press_key(KEY_P)
	check(not eyes.is_current(), "and back")
	await press_key(KEY_TAB)
	check(war.post() == "squad_leader" and war.own_squad() == own, "Tab goes back to the same squad")
	check(reads("Trust of your squad: "), "with what others think of its leader")

	await press_button("General")
	await press_key(KEY_F4)
	await press_key(KEY_2)
	await press_button("Squad 3")
	check(war.post() == "squad_leader" and war.own_squad() == 2 and war.own_platoon().y == 1, "the General can lead any squad in person")
	var saved := war.save()
	war.load(saved)
	check(war.save() == saved and war.own_squad() == 2, "it can be saved")

	await fast_forward_until(_fell_or_over)
	check(war.is_paused() or war.player_has_fallen(), "time can be sped up in first person until the day is over")
	if war.ending():
		check(reads("The last Order to reach you"), "the day ends with what the squad did")


## Plays on and answers every Order.
func _fell_or_over() -> bool:
	_answer()
	return game.war.player_has_fallen() or game.war.ending() != ""


func _answer() -> void:
	if game.get_node("LeaderScreen").waits_for_an_answer():
		await press_button("Obey")


func _until(done: Callable) -> void:
	for _frame in 1200:
		if done.call():
			return
		await process_frame


func _look(by: Vector2) -> void:
	var event := InputEventMouseMotion.new()
	event.screen_relative = by
	Input.parse_input_event(event)
	await frames(2)


func _click(button: MouseButton) -> void:
	await _hold(button, true)
	await _hold(button, false)


func _hold(button: MouseButton, pressed: bool) -> void:
	var event := InputEventMouseButton.new()
	event.button_index = button
	event.pressed = pressed
	Input.parse_input_event(event)
	await frames(2)
