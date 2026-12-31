extends "res://tests/playtest.gd"
## Falls as a Platoon Leader in a war without reloading, and goes on as someone else.

const SAVE := "user://test-death.json"
## Where the Soviets come from, east and north in metres.
const SOVIETS := Vector2i(2600, 640)
const FELL := "You are the nearest Platoon Leader now"


func play() -> void:
	DirAccess.remove_absolute(SAVE)
	game.save_path = SAVE
	check(reads("death is permanent"), "the choice of a Post says that death is permanent")
	await begin_in_summa("platoon_leader")
	await press_button("Obey")
	var war: WarSession = game.war
	check(not war.reloads(), "it is, unless the player chooses otherwise")
	check(reads("Your Skills: aim 50, hiding 50, stamina 50 of 100"), "the player starts as good as any new Finn")
	await press_key(KEY_F5)
	await press_key(KEY_F9)
	check(reads("Death is permanent in this war"), "nobody goes back in this war")
	check(game.war == war, "which goes on as it was")

	var platoon := war.own_platoon()
	await fast_forward_until(_has_fallen_in_the_open)
	check(war.is_paused() and reads(FELL), "time stands still, and the player hears who they are now")
	check(war.post() == "platoon_leader" and war.own_platoon() != platoon and not war.player_has_fallen(), "they lead another platoon")
	check(reads("Your Skills: aim 0, hiding 0, stamina 0 of 100"), "with no Skills")
	check(reads("Standing with the Branch General: 0 of 100"), "Headquarters doesn't know them")
	check(range(40, 91).any(func(trust: int) -> bool: return reads("Trust of your squads: %d of 100" % trust)), "but the squads give them a chance")
	check(not war.can_take("platoon_leader", platoon, 0), "the dead stay dead")
	check(FileAccess.get_file_as_string(SAVE) == war.save(), "the save goes on with them too")

	var other := WarSession.start(99, "platoon_leader", true)
	SaveFile.write(SAVE, other.save())
	game._save_over_this_war()
	check(FileAccess.get_file_as_string(SAVE) == other.save(), "a save of another war is left alone")
	await press_key(KEY_F9)
	check(game.war != war and game.war.reloads(), "and can be loaded")
	DirAccess.remove_absolute(SAVE)


## Takes the platoon to the Soviets and walks up to them until they hit the player.
func _has_fallen_in_the_open() -> bool:
	if reads(FELL):
		return true
	if game.get_node("LeaderScreen").waits_for_an_answer():
		press_button("Obey")
	if game.war.ending():
		game.start_next_day()
	if game.war.is_fighting():
		game.war.walk(game.war.along_the_line().rotated(-PI / 2.0))
	elif game.war.marches_to().is_empty():
		game.war.march(SOVIETS)
	return false
