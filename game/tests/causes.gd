extends "res://tests/playtest.gd"
## Opens the causes from every Post, and follows what has happened back and forward.


func play() -> void:
	await press_button("Branch General")
	var war: WarSession = game.war
	await fast_forward_until(func() -> bool: return not war.events("platoons", "fights", war.event_count(), 1).is_empty())
	# So that the fight has cost men, and nobody has written about it yet.
	await fast_forward_until(func() -> bool: return war.event(war.events("platoons", "fates", war.event_count(), 1)[0]).began > war.unix_time() - 600)
	await press_button("Causes")
	check(reads("What happened, and why") and war.is_paused(), "the button shows what has happened, and time stands still")
	var before := war.event_count()
	await frames(30)
	check(war.event_count() == before, "nothing happens meanwhile")

	var newest := war.events("platoons", "fates", before, 60)
	check(is_newest_first(newest), "the newest events come first")
	await press_button("Platoons")
	await press_button("Men and Morale")
	check(offers(WarText.event(war.event(newest[0]))), "the list shows what the player looks for")
	check(reads("Choose an event"), "nothing is chosen yet")
	await press_button(WarText.event(war.event(newest[0])))
	check(reads("What led to it") and reads("What came of it"), "an event shows its causes and effects")
	var cause: int = war.event(newest[0]).causes[0]
	check(newest[0] in war.event(cause).effects, "a cause knows its effects")
	await press_button(WarText.event(war.event(cause)))
	check(reads(WarText.event(war.event(cause))), "a cause can be chosen in turn")
	await press_button("Back")
	check(reads(WarText.event(war.event(newest[0]))), "Back goes to the event before it")

	await press_button("Every link")
	check(reads("Working (") and reads("Without effect") and reads("Never happened"), "every link between the levels says how it does")
	for link: Dictionary in war.links():
		var told := "%s → %s" % [link.cause, link.effect]
		if link.causes > 0:
			told += " (%d of %d times)" % [link.led_on, link.causes]
		if not reads(told):
			check(false, "every link names both levels and how often it worked: " + told)
	await press_button(WarText.event(war.event(newest[0])))
	check(reads("What led to it"), "an event can be chosen again")

	var everyone := war.events("", "", before, before)
	check(everyone.size() == before, "every event is listed")
	var beginnings: Array[int] = []
	for number in everyone:
		var event := war.event(number)
		check_words(WarText.event(event))
		if event.causes.is_empty() and not event.by_the_player:
			beginnings.append(number)
	check(beginnings == [0], "everything but the beginning has a cause")
	await press_key(KEY_F6)
	check(not reads("What happened, and why") and not war.is_paused(), "F6 closes it, and time goes on")

	await press_button("Squad Leader")
	await press_key(KEY_F6)
	check(reads("What happened, and why") and Input.mouse_mode == Input.MOUSE_MODE_VISIBLE, "F6 opens it in first person, with the mouse")
	await press_key(KEY_ESCAPE)
	check(not reads("What happened, and why"), "Escape closes it")


func check_words(told: String) -> void:
	if "{" in told or "}" in told:
		check(false, "this is in plain words: " + told)


func is_newest_first(numbers: PackedInt32Array) -> bool:
	for index in range(1, numbers.size()):
		if numbers[index] >= numbers[index - 1]:
			return false
	return not numbers.is_empty()
