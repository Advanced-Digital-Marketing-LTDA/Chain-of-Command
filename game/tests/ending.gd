extends "res://tests/playtest.gd"
## Gives up one division after the other, from any of them, until the war on the Isthmus is over.


func play() -> void:
	var divisions := WarSession.divisions()
	await press_button(divisions.pick_random().name)
	await press_button("Division General")
	var war: WarSession = game.war
	var gone: Array[int] = []
	while war.ending() == "" and gone.size() < divisions.size():
		var division := war.division()
		check(division not in gone, "nobody goes to a division that is gone")
		await _check_the_question(war)
		game.play_at(60)
		await frames(randi_range(1, 60))
		await press_button("Surrender")
		await press_button("Surrender now")
		gone.append(division)
		if gone.size() == divisions.size():
			await fast_forward_until(func() -> bool: return war.ending() != "", 60)
		else:
			check(war.division() != division and war.is_general(), "the player is the general of another division")
			check(reads("Your division has surrendered.") and reads("nobody knows you there yet"), "and hears about it")
			check(not game._day_end.visible, "while the war goes on")
	check(war.winner() == "soviets", "the Soviets win once every division is gone")
	check(war.ending() != "" and war.is_paused(), "and then it is over")
	check(game._day_end.visible and reads(game._day_end.WAR_WINNERS.soviets), "the screen says who has won")


func _check_the_question(war: WarSession) -> void:
	var division := war.division()
	await press_button("Overview")
	await press_button("Surrender")
	check(reads(game._general.COSTS_THE_DIVISION), "whoever wants to surrender hears what it costs")
	await press_button("Fight on")
	check(war.division() == division and war.ending() == "" and offers("Surrender"), "and can still fight on")
