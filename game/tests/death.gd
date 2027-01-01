extends "res://tests/playtest.gd"
## Falls as a Platoon Leader in a war without reloading, and goes on as someone else.

const SAVE := "user://test-death.json"
## Where the Soviets come from, east and north in metres.
const SOVIETS := Vector2i(2600, 640)

var _first_platoon: Vector2i


func play() -> void:
	DirAccess.remove_absolute(SAVE)
	game.save_path = SAVE
	await begin_in_summa("platoon_leader")
	await press_button("Obey")
	var war: WarSession = game.war
	await press_key(KEY_I)
	check(not war.reloads(), "it is, unless the player chooses otherwise")
	var skills := war.player_skills()
	check(skills.aim > 0 and skills.hiding > 0 and skills.stamina > 0 and _shows_the_skills(), "the player starts with some Skill")
	await press_key(KEY_F5)
	var said: String = game._hud._message.text
	await press_key(KEY_F9)
	check(game.war == war and game._hud._message.text != said, "nobody goes back in this war, and the player hears so")

	_first_platoon = war.own_platoon()
	await fast_forward_until(_has_fallen_in_the_open)
	var says_who := func(why: String) -> bool: return reads(game.REPLACED % [why, game.LEADERS["platoon_leader"]])
	check(war.is_paused() and game.FELL.values().any(says_who), "time stands still, and the player hears who they are now")
	check(war.post() == "platoon_leader" and war.own_platoon() != _first_platoon and not war.player_has_fallen(), "they lead another platoon")
	skills = war.player_skills()
	check(skills.aim == 0 and skills.hiding == 0 and skills.stamina == 0 and _shows_the_skills(), "with no Skills")
	var regard := war.relations()
	check(regard.standing == 0 and regard.trust > 0, "Headquarters doesn't know them, but the squads give them a chance")
	check(shows([regard.trust, 100, regard.standing, 100], game._leader._squads), "and the player reads both")
	check(not war.can_take("platoon_leader", _first_platoon, 0), "the dead stay dead")
	check(FileAccess.get_file_as_string(SAVE) == war.save(), "the save goes on with them too")

	var other := WarSession.start(99, "platoon_leader", true)
	SaveFile.write(SAVE, other.save())
	game._save_over_this_war()
	check(FileAccess.get_file_as_string(SAVE) == other.save(), "a save of another war is left alone")
	await press_key(KEY_F9)
	check(game.war != war and game.war.reloads(), "and can be loaded")
	DirAccess.remove_absolute(SAVE)


func _shows_the_skills() -> bool:
	var skills: Dictionary = game.war.player_skills()
	return shows([skills.aim, skills.hiding, skills.stamina], game._leader._squads)


## Takes the platoon to the Soviets and walks up to them until they hit the player.
func _has_fallen_in_the_open() -> bool:
	if game.war.own_platoon() != _first_platoon:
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
