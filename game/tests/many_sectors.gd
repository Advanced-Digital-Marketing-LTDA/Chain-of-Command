extends "res://tests/playtest.gd"
## Fights 61 copies of Summa at once, saves the war and goes on.


func play() -> void:
	for box: CheckBox in root.find_children("*", "CheckBox", true, false):
		box.button_pressed = true
	await press_button("Branch General")
	var war: WarSession = game.war
	check(war.sectors() == 61, "the whole front is there")
	check(reads(WarText.other_sectors(war)), "the screen shows how the others stand")
	var midnight := war.unix_time() - posmod(war.unix_time(), 86400) + 86400
	await fast_forward_until(func() -> bool: return war.unix_time() >= midnight - 8 * 3600 or not war.ending().is_empty())
	check(not war.events("platoons", "fights", war.event_count(), 1).is_empty(), "the player's own Sector fights")
	await press_button("Causes")
	check(game._causes.visible, "the causes of the player's Sector are there")
	await press_button("Close")

	var history := WarText.history(war)
	var own := WarText.SECTOR % "31"
	check(not own in history and history.begins_with(WarText.SECTOR % "of the player"), "the player's Sector comes first in the history")
	for sector: int in [1, 30, 32, 61]:
		var at := history.find("\n" + WarText.SECTOR % str(sector))
		check(at > 0 and _has_causes(history.substr(at + 1, 20000)), "the history of Sector %d has causes" % sector)
	check(not "{" in history, "the history is in plain words")

	game.save_path = "user://many_sectors.json"
	war.set_paused(true)
	var time := war.unix_time()
	await press_button("Save")
	await press_button("Load")
	war = game.war
	check(war.sectors() == 61 and war.unix_time() == time, "the save holds the whole front")
	check(reads(WarText.other_sectors(war)), "the screen still shows how the others stand")
	game.play_at(960)
	await frames(30)
	check(war.unix_time() > time, "the war goes on")
	DirAccess.remove_absolute(game.save_path)


## Whether some event names an earlier one, by its number.
func _has_causes(history: String) -> bool:
	return Array(history.split("\n")).any(func(line: String) -> bool: return line.count("#") > 1)
