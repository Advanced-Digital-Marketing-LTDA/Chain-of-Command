extends "res://tests/playtest.gd"

const ROAD := 2


func play() -> void:
	await press_button("Branch General")
	var war: WarSession = game.war
	check(war.is_paused() and reads("None yet."), "the day starts paused, with no Reports")
	check(not game.get_node("Battlefield").visible, "the battlefield is out of sight")
	check(war.units().size() == 6 and reads("1st Company, at the lakeshore"), "there are six units, and one is chosen")
	check(reads("Its commander: "), "the commander's service record is shown")
	check(not reads(war.unit_temperament(0)), "their Temperament isn't named")
	check(war.unit_truths().is_empty() and war.stretch_truths().is_empty(), "the truth stays hidden")

	await click_unit(5)
	check(reads("6th Company, in reserve") and reads(WarText.WAIT), "clicking a unit on the map chooses it")
	await press_button("Remove commander")
	check(reads("A new commander is on the way") and reads("Fear: 15."), "removing a commander spreads Fear")
	await press_last_button("Remove commander")
	check(war.relations().fear == 15, "nobody is removed twice")

	await click_map(spot_of(0) + Vector2(0.0, 55.0))
	check(reads("1st Company, at the lakeshore"), "clicking the text below a unit chooses it")
	await press_key(KEY_6)
	check(reads("6th Company, in reserve"), "a number key chooses a unit")
	await press_key(KEY_7)
	check(reads("6th Company, in reserve"), "a number without a unit changes nothing")
	await click_map(spot_of(0) - Vector2(0.0, 120.0))
	check(war.unit_orders(5).size() == 1 and reads("6th Company, in reserve"), "clicking an empty place on the map sends nobody")

	await click_unit(4)
	await press_button("Send two engineers")
	check(war.units()[4].engineers_sent and not war.units()[5].engineers_sent, "engineers go to the chosen unit")
	await press_button("Road")
	check(war.units()[4].expected_at == ROAD, "a unit in reserve can be sent to a stretch")
	check(reads("Take over the road: with the Staff."), "the Order waits for the Staff")
	check(reads("Take over the trenches at the road and hold them until dark"), "the Staff turns it into an Order to the platoons")
	await press_last_button("Road")
	check(war.guns().next == ROAD, "the guns can be aimed")
	await press_button("Send a Report")
	check(reads("Send a Report: with the Staff."), "a demand for a Report waits for the Staff")

	await fast_forward_until(func() -> bool: return _arrived().any(_isnt_a_promise))
	check(war.speed() == 1, "a Report slows time")
	await frames(2)
	var report: Dictionary = _arrived().filter(_isnt_a_promise)[0]
	check(reads(WarText.unit_news(report.read_claim, report.read_losses, report.stretch)), "the General sees what the Report says")
	await fast_forward_until(func() -> bool: return war.units()[4].believed_at == ROAD)
	await frames(2)
	check(war.units()[2].believed_at == -1, "a unit that takes over sends the other into reserve")
	check(war.guns().aimed_at == ROAD, "the guns fire for the stretch they were aimed at")

	var saved := war.save()
	game.save_path = "user://test-general.json"
	game.save_war()
	game.load_war()
	DirAccess.remove_absolute(game.save_path)
	war = game.war
	check(war.is_general() and war.save() == saved, "a saved sector loads")

	await fast_forward_until(func() -> bool: return war.ending() != "")
	await frames(2)
	check(war.unit_truths().size() == 6, "the truth comes out at the end of the day")
	check(reads("What the Roll Call found") and reads("The unit wrote"), "the day ends with what the units really did and wrote")
	var panel: Control = game.get_node("DayEnd").get_child(0)
	check(root.get_visible_rect().encloses(panel.get_global_rect()), "it all fits on the screen")
	var fear: int = war.relations().fear
	await press_button("Execute")
	fear += 35
	check(war.relations().fear == fear and reads("A new commander comes"), "an execution spreads more Fear")
	await press_button("On to 18 December")
	check(war.ending() == "" and reads("Fear: %d." % fear), "the next day remembers the Fear")


## Clicks a unit where it is drawn on the Situation Map.
func click_unit(unit: int) -> void:
	await click_map(spot_of(unit))


func spot_of(unit: int) -> Vector2:
	return situation_map().spot_of(unit)


func situation_map() -> SituationMap:
	return root.find_children("*", "SituationMap", true, false)[0]


## Clicks this place on the Situation Map.
func click_map(spot: Vector2) -> void:
	var click := InputEventMouseButton.new()
	click.button_index = MOUSE_BUTTON_LEFT
	click.pressed = true
	click.position = situation_map().global_position + spot
	click.global_position = click.position
	root.push_input(click, true)
	await frames(2)


## Presses the last visible button that reads this, which belongs to the guns.
func press_last_button(text: String) -> void:
	var buttons := root.find_children("*", "Button", true, false).filter(func(button: Button) -> bool: return button.text == text and button.is_visible_in_tree())
	(buttons.back() as Button).pressed.emit()
	await frames(2)


func _arrived() -> Array[Dictionary]:
	var arrived: Array[Dictionary] = []
	for unit in game.war.units().size():
		arrived.append_array(game.war.unit_reports(unit).filter(func(report: Dictionary) -> bool: return report.has_arrived))
	return arrived


## A unit that promises to obey doesn't slow time.
func _isnt_a_promise(report: Dictionary) -> bool:
	return report.read_claim != "will_obey"
