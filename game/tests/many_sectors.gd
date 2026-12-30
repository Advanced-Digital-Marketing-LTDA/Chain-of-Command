extends "res://tests/playtest.gd"
## Fights 61 copies of Summa at once, saves the war and goes on.


func play() -> void:
	for box: CheckBox in root.find_children("*", "CheckBox", true, false):
		box.button_pressed = true
	await press_button("Branch General")
	var war: WarSession = game.war
	check(war.sectors() == 61, "the whole front is there")
	check(reads("60 other Sectors: 60 fought over, 0 held, 0 lost"), "the screen shows how the others stand")
	var midnight := war.unix_time() - posmod(war.unix_time(), 86400) + 86400
	await fast_forward_until(func() -> bool: return war.unix_time() >= midnight - 8 * 3600 or not war.ending().is_empty())
	check(not war.events("platoons", "fights", war.event_count(), 1).is_empty(), "the player's own Sector fights")
	await press_button("Causes")
	check(reads("What happened, and why"), "the causes of the player's Sector are there")
	await press_button("Close")

	var history := WarText.history(war)
	var own := history.find("Sector 31\n")
	check(own == -1 and history.begins_with("Sector of the player\n"), "the player's Sector comes first in the history")
	for sector: int in [1, 30, 32, 61]:
		var at := history.find("\nSector %d\n" % sector)
		check(at > 0 and " because of #" in history.substr(at, 20000), "the history of Sector %d has causes" % sector)
	check(not "{" in history, "the history is in plain words")

	game.save_path = "user://many_sectors.json"
	war.set_paused(true)
	var time := war.unix_time()
	await press_button("Save")
	await press_button("Load")
	war = game.war
	check(war.sectors() == 61 and war.unix_time() == time, "the save holds the whole front")
	check(reads("60 other Sectors"), "the screen still shows how the others stand")
	game.play_at(960)
	await frames(30)
	check(war.unix_time() > time, "the war goes on")
	DirAccess.remove_absolute(game.save_path)
