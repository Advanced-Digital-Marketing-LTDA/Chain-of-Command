extends "res://tests/playtest.gd"
## Goes across the map as the Platoon Leader, and changes to the Branch General and back.

const REAR := Vector2i(2900, 3600)


func play() -> void:
	await begin_in_summa("platoon_leader")
	await press_button("Obey")
	var war: WarSession = game.war
	check(reads(WarText.where(war.leader_place())), "the small map says where the platoon is")
	await press_key(KEY_I)
	check(not war.wire().is_empty() and not reads(WarText.TELEPHONE.none), "there is a telephone in the strongpoint")
	await press_key(KEY_M)
	await click_map(REAR)
	check(war.marches_to() == [REAR] or Vector2(war.marches_to()[0]).distance_to(REAR) < 10.0, "a click on the map sends the platoon there")
	check(not game._leader.uses_the_arrow_keys() and shows([_km_to(REAR)], game._leader._here), "the map closes, and the way is shown")
	await fast_forward_until(_has_arrived)
	check(Vector2(war.leader_place()).distance_to(REAR) < 60.0, "the platoon gets there")
	check(shows([_km_to(war.ordered_to())], game._leader._here), "the small map says how far away the Order is")
	check(war.wire().is_empty() and reads(WarText.TELEPHONE.none), "there is no telephone out there, and the player can read that")

	var time := war.unix_time()
	var losses := war.losses()
	var place := war.platoon_place()
	await press_button("Division")
	check(war.is_general() and war.is_paused() and game._general.visible, "the button changes to the Branch General")
	check(war.unix_time() == time and not game.get_node("Battlefield").visible, "the battle stands still meanwhile")
	await press_key(KEY_5)
	await press_key(KEY_D)
	await click_map(REAR)
	check(war.unit_orders(4).back().task == "defend", "the General sends the company")
	await press_key(KEY_TAB)
	check(not war.is_general() and offers("Division"), "Tab changes back")
	check(Vector2(war.platoon_place()).distance_to(place) < 30.0 and war.losses() == losses, "the platoon is where it was")
	await fast_forward_until(func() -> bool: return game.get_node("LeaderScreen").waits_for_an_answer())
	check(reads(WarText.order(war.order())), "the Order of the General reaches the platoon")
	var saved := war.save()
	war.load(saved)
	check(war.save() == saved, "it can be saved anywhere")


func _km_to(place: Vector2) -> String:
	return "%.1f" % (Vector2(game.war.leader_place()).distance_to(place) / 1000.0)


func _has_arrived() -> bool:
	if game.get_node("LeaderScreen").waits_for_an_answer():
		press_button("Obey")
	return game.war.marches_to().is_empty()


func click_map(place: Vector2i) -> void:
	for map: SituationMap in root.find_children("*", "SituationMap", true, false):
		if map.is_visible_in_tree() and not map.is_small:
			var click := InputEventMouseButton.new()
			click.button_index = MOUSE_BUTTON_LEFT
			click.pressed = true
			await frames(2)
			click.position = map.global_position + map.spot(place)
			click.global_position = click.position
			root.push_input(click, true)
			await frames(2)
			return
