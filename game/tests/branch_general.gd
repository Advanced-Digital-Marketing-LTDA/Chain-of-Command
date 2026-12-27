extends "res://tests/playtest.gd"


func play() -> void:
	await press_button("Branch General")
	var war: WarSession = game.war
	check(war.is_paused() and reads("None yet."), "the day starts paused, with no Reports")
	check(not game.get_node("Battlefield").visible, "the battlefield is out of sight")

	await press_button("Send the reserve squad")
	check(war.reserve().size() > 0, "the reserve can be sent")
	await fast_forward_until(func() -> bool: return _arrived().size() > 0)
	var report: Dictionary = _arrived()[0]
	check(war.speed() == 1, "a Report slows time")
	await frames(2)
	check(reads(WarText.news(report.read_claim, report.read_losses)), "the General sees what the Report says")

	await fast_forward_until(func() -> bool: return _arrived().any(_tells_of_the_reserve))
	await frames(2)
	check(reads(WarText.CLAIMS["reserve_arrived"]), "a Report says the reserve arrived")

	await press_button(WarText.TASKS["withdraw"])
	check(war.last_order().task == "withdraw", "an Order can be sent")
	await fast_forward_until(func() -> bool: return war.ending() != "")
	await frames(2)
	check(war.ending() != "held", "a platoon told to withdraw leaves the line")
	check(reads("The platoon pulled back at"), "the day ends with when the platoon left")
	check(reads("and arrived at " + WarText.clock(war.reserve().arrives_at)), "the day ends with when the reserve arrived")
	check(reads("The platoon wrote"), "the day ends with what the platoon really wrote")


func _arrived() -> Array[Dictionary]:
	return game.war.reports().filter(func(report: Dictionary) -> bool: return report.has_arrived)


func _tells_of_the_reserve(report: Dictionary) -> bool:
	return report.read_claim == "reserve_arrived"
