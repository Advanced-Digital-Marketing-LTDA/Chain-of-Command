extends "res://tests/playtest.gd"
## Opens the causes from every Post, and follows what has happened back and forward.


func play() -> void:
	await begin_in_summa("general")
	var war: WarSession = game.war
	await fast_forward_until(func() -> bool: return not war.events("platoons", "fights", war.event_count(), 1).is_empty())
	# So that the fight has cost men, and nobody has written about it yet.
	await fast_forward_until(func() -> bool: return war.event(war.events("platoons", "fates", war.event_count(), 1)[0]).began > war.unix_time() - 600)
	await press_in_the_menu("Causes")
	check(game._causes.visible and war.is_paused(), "the button shows what has happened, and time stands still")
	var before := war.event_count()
	await frames(30)
	check(war.event_count() == before, "nothing happens meanwhile")

	var newest := war.events("platoons", "fates", before, 60)
	check(is_newest_first(newest), "the newest events come first")
	await press_button("Platoons")
	await press_button("Men and Morale")
	check(offers(WarText.event(war.event(newest[0]))), "the list shows what the player looks for")
	check(_shown() != WarText.event(war.event(newest[0])), "nothing is chosen yet")
	await press_button(WarText.event(war.event(newest[0])))
	var cause: int = war.event(newest[0]).causes[0]
	check(_shown() == WarText.event(war.event(newest[0])) and offers(WarText.event(war.event_and_causes(cause))), "an event shows its causes")
	check(newest[0] in war.event(cause).effects, "a cause knows its effects")
	await press_button(WarText.event(war.event(cause)))
	check(_shown() == WarText.event(war.event(cause)) and offers(WarText.event(war.event(newest[0]))), "a cause can be chosen in turn, and shows its effects")
	await press_button("Back")
	check(_shown() == WarText.event(war.event(newest[0])), "Back goes to the event before it")

	await press_button("Every link")
	var links := war.links()
	var is_counted := func(status: String) -> bool:
		var those := links.filter(func(link: Dictionary) -> bool: return link.status == status).size()
		return reads(CausesScreen.STATUSES[status]) and shows([those, links.size()], game._causes)
	check(CausesScreen.STATUSES.keys().all(is_counted), "every link between the levels says how it does")
	for link: Dictionary in links:
		var tells := func(line: Label) -> bool:
			var names_both: bool = link.cause in line.text and link.effect in line.text
			return names_both and (link.causes == 0 or shows([link.led_on, link.causes], line))
		if not game._causes._story.get_children().any(tells):
			check(false, "every link names both levels and how often it worked: %s, %s" % [link.cause, link.effect])
	await press_button(WarText.event(war.event(newest[0])))
	check(_shown() == WarText.event(war.event(newest[0])), "an event can be chosen again")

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
	check(not game._causes.visible and not war.is_paused(), "F6 closes it, and time goes on")

	await begin_in_summa("squad_leader")
	await press_key(KEY_F6)
	check(game._causes.visible and Input.mouse_mode == Input.MOUSE_MODE_VISIBLE, "F6 opens it in first person, with the mouse")
	await press_key(KEY_ESCAPE)
	check(not game._causes.visible, "Escape closes it")


## How the event whose causes and effects are on the screen is told, or what is there instead of one.
func _shown() -> String:
	return (game._causes._story.get_child(0) as Label).text


func check_words(told: String) -> void:
	if "{" in told or "}" in told:
		check(false, "this is in plain words: " + told)


func is_newest_first(numbers: PackedInt32Array) -> bool:
	for index in range(1, numbers.size()):
		if numbers[index] >= numbers[index - 1]:
			return false
	return not numbers.is_empty()
