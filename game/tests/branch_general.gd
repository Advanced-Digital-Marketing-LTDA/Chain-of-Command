extends "res://tests/playtest.gd"

## Behind the line, where a company from there gets without a fight.
const QUIET := Vector2i(6500, 5300)
const SUMMA := Vector2i(3300, 2650)


func _init() -> void:
	# The Finns still hold a major Strategic Point after the first day.
	war_seed = 9


func play() -> void:
	await press_button("Branch General")
	var war: WarSession = game.war
	check(war.is_paused() and reads("None yet."), "the day starts paused, with no Reports")
	check(not game.get_node("Battlefield").visible, "the battlefield is out of sight")
	var platoons := 0
	for unit in war.units():
		platoons += unit.platoons.size()
	check(platoons == 18 and reads("1st Company, 2.1 km west of Summa"), "eighteen platoons are on the map, and one company is chosen")
	check(war.strategic_points().size() == 13 and reads("Hold Summa and the Lähde road junction"), "the Strategic Points are known")
	check(reads("Its commander: "), "the commander's service record is shown")
	check(not reads(war.unit_temperament(0)), "their Temperament isn't named")
	check(war.unit_truths().is_empty() and war.sector_truth().is_empty(), "the truth stays hidden")

	await click_map(war.units()[5].platoons[0])
	check(reads("6th Company, "), "clicking a platoon on the map chooses its company")
	await click_map(QUIET)
	check(reads("6th Company, ") and war.unit_orders(5).size() == 1, "a click elsewhere on the map sends nobody")
	await press_button("Remove commander")
	check(reads("A new commander is on the way") and reads("Fear: 15."), "removing a commander spreads Fear")
	check(not reads("Fear of you:"), "nobody knows what the new commander thinks")

	await press_key(KEY_5)
	check(reads("5th Company, "), "a number chooses a company")
	await press_button("Send engineers")
	check(war.units()[4].engineers_sent and not war.units()[5].engineers_sent, "engineers go to the chosen company")
	await press_button("Defend")
	check(reads("Choose where the 5th Company should defend."), "the game asks for a place")
	await press_key(KEY_ESCAPE)
	await click_map(QUIET)
	check(war.unit_orders(4).size() == 1, "an Order that was called off isn't sent")
	await press_button("Defend")
	await click_map(QUIET)
	var order: Dictionary = war.unit_orders(4).back()
	check(order.task == "defend" and Vector2(order.to).distance_to(QUIET) < 10.0, "a company is sent to the place that was clicked")
	check(reads("Defend, ") and reads("with the Staff."), "the Order waits for the Staff")
	await click_map(SUMMA)
	check(war.unit_orders(4).size() == 2, "one click sends one Order")
	await press_key(KEY_6)
	await press_button("Withdraw to")
	await press_key(KEY_UP)
	await press_key(KEY_RIGHT)
	check(war.unit_orders(5).size() == 1, "the arrow keys send nobody")
	await press_key(KEY_ENTER)
	order = war.unit_orders(5).back()
	check(order.task == "withdraw_to" and order.to == Vector2i(3600, 3100), "Enter sends the company to the place under the target")
	await press_key(KEY_ENTER)
	check(war.unit_orders(5).size() == 2, "Enter does nothing when no place is asked for")
	await press_key(KEY_5)
	await press_key(KEY_G)
	await click_map(SUMMA)
	var guns := war.guns()
	check(guns.missions.size() == 1 and guns.shells == 1050, "the guns are told to fire, with the shells they have")
	await press_button("Send a Report")
	check(reads("Send a Report: with the Staff."), "a demand for a Report waits for the Staff")
	check(reads("Standing with you: 50.  Trust in you: 40.  Fear of you: 15.  Fights of the company: 0."), "each commander has their own Standing, Trust and Fear")
	await press_key(KEY_6)
	await press_key(KEY_P)
	check(reads("Choose where ten men of the 6th Company"), "the game asks where a Patrol should go")
	await click_map(QUIET)
	order = war.unit_orders(5).back()
	check(order.task == "patrol" and Vector2(order.to).distance_to(QUIET) < 10.0, "a Patrol is sent to the place that was clicked")
	await fast_forward_until(func() -> bool: return _arrived().any(_is_from_a_patrol))
	await frames(2)
	check(reads("Our Patrol is back and saw nobody"), "the Patrol's Report is read")

	await fast_forward_until(func() -> bool: return _arrived().any(_is_news))
	check(war.speed() == 1, "a Report slows time")
	await frames(2)
	var report: Dictionary = _arrived().filter(_is_news)[0]
	check(reads(WarText.unit_news(report.read_claim, report.read_losses, report.read_enemies)), "the General sees what the Report says")
	await fast_forward_until(func() -> bool: return not war.known_enemies().is_empty())
	await fast_forward_until(func() -> bool: return _is_at(war.units()[4].platoons, QUIET))
	check(war.guns().missions.is_empty(), "the guns have fired")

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
	check(reads("What the Roll Call found") and reads("You read"), "the day ends with what the units really did and wrote")
	var panel: Control = game.get_node("DayEnd").get_child(0)
	check(root.get_visible_rect().encloses(panel.get_global_rect()), "it all fits on the screen")
	var fear: int = war.relations().fear
	await press_button("Execute")
	fear += 35
	check(war.relations().fear == fear and reads("A new commander comes"), "an execution spreads more Fear")
	var fallen: int = war.sector_truth().all_losses
	var points: Array = war.sector_truth().points
	await press_button("On to 18 December")
	check(war.ending() == "" and reads("Fear: %d." % fear), "the next day remembers the Fear")
	check(reads("18 December 1939") and reads("00:00"), "it begins at midnight")
	check(war.strategic_points() == points, "whoever held a Strategic Point still does")
	check(reads("Came at midnight: %d shells" % war.arrived().shells), "the shells that came are shown")
	var held: Vector2i = war.supply_points().finns
	check(reads("%d%% of your men and shells" % roundi(100.0 * held.x / held.y)), "the share of the supplies that gets through is shown")
	check(reads("Your skill as a General: %d%%" % war.general_skill()), "the General's own skill is shown")
	var nights: Vector2i = war.nights_held()
	check(nights.y == 5 and reads("Nights held: %d of 5." % nights.x), "the nights that the Finns have held on are shown")
	await fast_forward_until(func() -> bool: return war.ending() != "")
	check(war.sector_truth().all_losses >= fallen, "the battle goes on")
	await press_button("Start a new war")
	await press_button("Branch General")
	war = game.war
	await fast_forward_until(func() -> bool: return war.units().any(_needs_a_radio))
	var asks := war.units().find_custom(_needs_a_radio)
	await press_key(KEY_1 + asks as Key)
	await press_button(WarText.RADIO_HELP[war.units()[asks].radio_needs])
	check(not _needs_a_radio(war.units()[asks]), "a company that asks for a radio gets what it needs")
	await press_button("Surrender")
	check(war.ending() == "" and reads("The Soviets win the battle if you surrender."), "the game asks before it gives up")
	await press_button("Fight on")
	check(war.ending() == "" and offers("Surrender"), "a General who thinks again fights on")
	await press_button("Surrender")
	await press_button("Give up the battle")
	check(war.winner() == "soviets" and war.victory() == "surrender", "a surrender ends the battle at once")
	check(reads("You have surrendered") and reads("The Soviets have won") and not offers("On to 18 December"), "there is no next day")


## Clicks the Situation Map where this place is drawn.
func click_map(place: Vector2i) -> void:
	var map: SituationMap = root.find_children("*", "SituationMap", true, false)[0]
	await frames(2)
	var click := InputEventMouseButton.new()
	click.button_index = MOUSE_BUTTON_LEFT
	click.pressed = true
	click.position = map.global_position + map.spot(place)
	click.global_position = click.position
	root.push_input(click, true)
	await frames(2)


func _is_at(platoons: Array[Vector2i], place: Vector2i) -> bool:
	return platoons.any(func(platoon: Vector2i) -> bool: return Vector2(platoon).distance_to(place) < 300.0)


func _arrived() -> Array[Dictionary]:
	var arrived: Array[Dictionary] = []
	for unit in game.war.units().size():
		arrived.append_array(game.war.unit_reports(unit).filter(func(report: Dictionary) -> bool: return report.has_arrived))
	return arrived


func _is_from_a_patrol(report: Dictionary) -> bool:
	return report.read_claim == "patrol_saw_nobody"


## These don't slow time.
func _is_news(report: Dictionary) -> bool:
	return report.read_claim not in ["will_obey", "all_quiet"]


func _needs_a_radio(unit: Dictionary) -> bool:
	return unit.radio_needs != ""
