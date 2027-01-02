extends Node3D

## Why nobody goes after a tank.
const NO_HUNT: Dictionary[String, String] = {
	"no_tank": "No tank is attacking your platoon.",
	"no_charge": "Nobody there has a charge left.",
}
const ALERTS: Dictionary[String, String] = {
	"shelling_began": "Shelling has begun. Time is back to normal speed.",
	"our_guns_fire": "Our guns are firing close to you. Keep your men away from where the shells land.",
	"bombs_fall": "Aircraft are dropping bombs close to you. Time is back to normal speed.",
	"airfield_bombed": "Soviet aircraft have bombed one of our airfields. The Air tab shows the damage.",
	"aircraft_answered": "Your corps has answered you about aircraft.",
	"attack_began": "Soviet infantry and tanks are coming out of the far trees. Keep down with C to let the tanks drive past.",
	"soviets_close": "Soviets are close by. Time is back to normal speed.",
	"attack_over": "The attack is over. Press N to send a Report.",
	"overrun": "The Soviets have broken through you and gone on. Get your men somewhere safe, or strike them from behind.",
	"got_away": "You have got away from the Soviets, and they have lost sight of you.",
	"shot_at": "You are being shot at! Time is back to normal speed.",
	"soviets_ahead": "Soviets ahead! They are holding their ground.",
	"place_reached": "You have arrived.",
	"tank_destroyed": "A Soviet tank has been destroyed.",
	"bunker_lost": "A tank has destroyed one of your bunkers.",
	"tank_gun_lost": "A tank has destroyed your anti-tank gun.",
	"reserve_arrived": "The reserve squad has arrived. Press 5 to choose it.",
	"new_men_arrived": "New men have come for your platoon.",
	"engineers_arrived": "Two engineers have arrived. They repair the wire and then go back to Headquarters.",
	"wire_cut": "A shell has cut the telephone wire. You can ask for engineers in a Report.",
	"wire_repaired": "The telephone works again.",
	"radio_lost": "The radio is lost. You can ask for another in a Report.",
	"radio_man_arrived": "Another Radio Man has arrived.",
	"radio_recovered": "The radio works again.",
	"runner_presumed_dead": "A Runner hasn't come back. He is presumed dead, and your Report may be lost.",
	"order_arrived": "A new Order has arrived.",
	"directed": "Your division has a new Order from above.",
	"lost_the_corps": "The General of the Army has removed you from your corps. You are the officer who takes it over, with no Standing of your own.",
	"lost_the_army": "The Supreme Commander has removed you from your army. You are the officer who takes it over, with no Standing of your own.",
	"report_demanded": "Headquarters demands a Report within the hour. Press N.",
	"caught_lying": "Headquarters has caught you in a lie. It will send no more help today.",
	"squad_disobeyed": "A squad won't do what you told it. Your men don't trust you enough.",
	"men_ran": "Some of your men are running. Run over to them to bring them back.",
	"squad_ran": "A whole squad is running to the rear.",
	"leader_fell": "You have been hit. Your men fight on without you. Press Tab to become someone else.",
	"platoon_leader_fell": "The Platoon Leader has fallen. A sergeant leads the platoon now.",
	"help_arrived": "The Platoon Leader has sent more men to your squad.",
	"battle_over": "The day is over.",
	"division_lost": "Nobody is left in your division.",
	"halt": "“Halt! Get back here!” Turn back, or they shoot.",
	"job_given": "Your Squad Leader sends you on a job.",
	"job_done": "Your job is done.",
	"job_missed": "You let your job be, and your Squad Leader has noticed.",
	"get_back": "Your Squad Leader is looking for you. Get back to your squad.",
	"own_man_hit": "You have hit one of your own men, and others saw it.",
	"own_man_murdered": "You have murdered one of your own men, and others saw it.",
}
## What whoever is in a squad is told of shots.
const SQUAD_SHOT_AT := "You or your squad are being shot at! Time is back to normal speed."
## What a soldier is told instead.
const SOLDIER_ALERTS: Dictionary[String, String] = {
	"leader_fell": "You have been hit. Your squad fights on without you. Press Tab to become someone else.",
	"men_ran": "Some of your squad are running to the rear.",
	"our_guns_fire": "Our guns are firing close to you. Keep away from where the shells land.",
	"attack_began": "Soviet infantry and tanks are coming out of the far trees.",
	"attack_over": "The attack is over.",
	"overrun": "The Soviets have broken through you and gone on.",
	"reserve_arrived": "The reserve squad has arrived.",
}
## The keys that give commands and write Reports, which a soldier does not.
const LEADERS_KEYS: Array[Key] = [KEY_1, KEY_2, KEY_3, KEY_4, KEY_5, KEY_6, KEY_B, KEY_C, KEY_COMMA, KEY_F, KEY_G, KEY_N, KEY_O, KEY_PERIOD, KEY_T]
const REPLACED := "%s You are the nearest %s now, with no Skills and no experience. Your squads trust you a little less than the leader before you."
const REPLACED_SOLDIER := "%s You are the nearest soldier now, with no Skills and no experience."
const REPLACED_GENERAL := "%s You are the officer who takes over the division, with little Skill and no Standing of your own."
const SURRENDERED := "Your division has surrendered."
## What the player hears once they have fallen, by what hit them.
const FELL: Dictionary[String, String] = {
	"replaced": "You have fallen.",
	"replaced_by_bullet": "A bullet has killed you.",
	"replaced_by_shell": "A shell has killed you.",
	"replaced_by_grenade": "A hand grenade has killed you.",
	"replaced_by_hand": "A Soviet has killed you hand to hand.",
}
const LEADERS: Dictionary[String, String] = {
	"platoon_leader": "Platoon Leader",
	"squad_leader": "Squad Leader",
	"soldier": "soldier",
}
const POSTS: Array[String] = ["army_general", "corps_general", "general", "platoon_leader", "squad_leader", "soldier"]
## How far a soldier's squad has to be sent before they are told so again, in metres.
const A_NEW_PLACE := 20
const TAKEN: Dictionary[String, String] = {
	"army_general": "You are the General of the Army now. Your Corps Generals command the divisions, as far as they obey you.",
	"corps_general": "You are the Corps General now. The AI commands your divisions, as far as they obey you.",
	"general": "You are the %s now. The AI leads your platoon.",
	"platoon_leader": "You lead your platoon now. The AI commands the sector.",
	"squad_leader": "You lead your squad now. The AI leads the platoon.",
	"soldier": "You are a soldier in a squad now. Your Squad Leader gives you your Orders.",
}
## What the player hears when they set out on the march alone, with their squad, or with their platoon.
const MARCHES: Dictionary[String, String] = {
	"platoon_leader": "The whole platoon is on its way %s. Press WASD to stop.",
	"squad_leader": "Your squad is on its way %s. Press WASD to stop.",
	"soldier": "You are on your way %s. Press WASD to stop.",
}
## The squad that the player leads unless they choose another one: the middle one.
const FIRST_SQUAD := 1
## Shadows reach this far in first person, and gunfire is as thick as for a camera that shows this many
## metres.
const SHADOWS_IN_PERSON := 130.0
const SHOWN_IN_PERSON := 12.0
## From above, the player hears from this high over the ground, as part of what the camera shows.
const HEARS_FROM := 0.35
## In seconds.
const SILENT_BEFORE_THE_END := 0.15
## How much lower messages stand there, in pixels.
const BELOW_THE_COMPASS := 48.0
## For how many seconds the compass, the clock and the Order show in first person.
const LOOKS_THEM_UP_FOR := 8.0
## More frames in a second would only heat the computer.
const FRAMES := 60
const FRAMES_IN_THE_BACKGROUND := 10
## The test of the graphics card looks at the trenches of Summa.
const TEST_SEED := 1939
const RUN_KEYS: Dictionary[Key, Vector2] = {
	KEY_W: Vector2.UP,
	KEY_A: Vector2.LEFT,
	KEY_S: Vector2.DOWN,
	KEY_D: Vector2.RIGHT,
}
## The camera looks from this side, so up on screen is towards the far corner.
const CAMERA_SIDE := Vector3(0.579228, 0.573576, 0.579228)
## How far off it is, at least and for each metre that it shows, so that no ground is behind it.
const CAMERA_AWAY := 150.0
const AWAY_FOR_A_METRE := 1.2
## How many metres it shows from top to bottom: at first, at least and at most.
const SHOWS := 60.0
const SHOWS_LEAST := 25.0
const SHOWS_MOST := 340.0
const ZOOM_STEP := 1.15
## The arrow keys move the camera by this much of what it shows in a second.
const PANS := 0.9
const PAN_KEYS: Dictionary[Key, Vector2] = {
	KEY_UP: Vector2.UP,
	KEY_LEFT: Vector2.LEFT,
	KEY_DOWN: Vector2.DOWN,
	KEY_RIGHT: Vector2.RIGHT,
}
## Metres the camera looks ahead of the Platoon Leader, towards the enemy.
const LOOK_AHEAD := 16.0
const SCREEN_TO_GROUND := -PI / 4.0

@export var save_path := "user://war.json"
## Where the play log goes. The game that people download writes it next to itself. Every game overwrites it.
@export var log_path := ""
## Where everything that has happened and why goes, so that it can be sent to someone. It is overwritten too.
@export var history_path := ""
## In seconds. A War that needs longer than this in a frame for its speed goes slower.
@export var war_time_per_frame := 0.008
## What the player reads, the maps and the light are brought up to date so often, in seconds of real time. A key,
## a click or news does it at once. Men and the player's eyes move in every frame.
@export var screens_rest_for := 0.05

## Nothing until the player has chosen a Post.
var war: WarSession

## How far the camera looks ahead now, as x and z.
var _ahead := Vector2(0.0, -LOOK_AHEAD)
## Whether the camera stays with the Platoon Leader, and where it looks otherwise, as x and z.
var _follows := true
var _looks_at := Vector2.ZERO
## How long the screens have rested, and whether something has happened that the player must see at once.
var _rested := 0.0
var _has_news := true
## Whether the war goes on by itself once the game's window is in front again.
var _waits_for_the_player := false
## Whether the Platoon Leader sees through their own eyes. A Squad Leader always does.
var _leads_in_person := false
## What a soldier was last told that the squad is to do.
var _order_told := []
var _squad := FIRST_SQUAD
## Every division as the player last heard who commands there, and in which hour of the war that was.
var _divisions: Array[Dictionary] = []
var _heard_at := 0
## Whether the mouse turns the player's head.
var _holds_the_mouse := false
## For how many more seconds the player looks up the compass, the clock and their Order.
var _looks_up := 0.0
var _snow := FallingSnow.new()
var _under_fire := UnderFire.new()
var _sounds := Sounds.new()
var _log := PlayLog.new()
var _causes := CausesScreen.new()
var _automation := AutomationScreen.new()
## Nothing unless the player walks over the Isthmus.
var _isthmus: IsthmusView

@onready var _battlefield: BattlefieldView = $Battlefield
@onready var _camera: Camera3D = $Camera
@onready var _eyes: FirstPerson = $FirstPerson
@onready var _eye_level: EyeLevel = $EyeLevel
@onready var _daylight: Daylight = $Daylight
@onready var _hud: Hud = $Hud
@onready var _leader: LeaderScreen = $LeaderScreen
@onready var _general: GeneralScreen = $GeneralScreen
@onready var _corps: CorpsScreen = $CorpsScreen
@onready var _army: ArmyScreen = $ArmyScreen
@onready var _day_end: DayEnd = $DayEnd
@onready var _post_choice: PostChoice = $PostChoice


func _notification(what: int) -> void:
	match what:
		NOTIFICATION_APPLICATION_FOCUS_OUT:
			rest_in_the_background(true)
		NOTIFICATION_APPLICATION_FOCUS_IN:
			rest_in_the_background(false)
		NOTIFICATION_WM_CLOSE_REQUEST:
			_leave_the_game()


## While another window is in front, the war waits and hardly anything is drawn.
func rest_in_the_background(rests: bool) -> void:
	Engine.max_fps = FRAMES_IN_THE_BACKGROUND if rests else FRAMES
	if rests and _is_playing():
		toggle_pause()
		_waits_for_the_player = true
	elif not rests and _waits_for_the_player:
		_waits_for_the_player = false
		if not _is_playing():
			toggle_pause()


func _is_playing() -> bool:
	if _isthmus != null:
		return not _isthmus.is_paused
	return _can_play() and not war.is_paused()


## Leaving the game is no way back either.
func _leave_the_game() -> void:
	if war != null and not war.reloads():
		_save_over_this_war()
	_write_the_history()
	if _log.path:
		print("The play log is in ", _log.path)
	_log.close()
	# The engine takes a moment to let go of what was playing.
	set_process(false)
	_sounds.fall_silent()
	await get_tree().create_timer(SILENT_BEFORE_THE_END).timeout
	get_tree().quit()


func _ready() -> void:
	get_tree().auto_accept_quit = false
	_sounds.lost.connect(_hud.announce.bind("The sound output is gone. Save, then start the game again to hear it."))
	add_child(_snow)
	add_child(_sounds)
	add_child(_causes)
	add_child(_automation)
	add_child(_under_fire)
	_eyes.sounded.connect(_sounds.play_own)
	_eyes.was_hit.connect(_under_fire.reddens)
	_sounds.burst_beside.connect(_shell_bursts_beside)
	_hud.announced.connect(_note)
	_hud.pause_pressed.connect(toggle_pause)
	_hud.speed_pressed.connect(play_at)
	_hud.save_pressed.connect(save_war)
	_hud.load_pressed.connect(load_war)
	_hud.causes_pressed.connect(show_causes)
	_hud.automation_pressed.connect(show_automation)
	_hud.post_pressed.connect(take_post)
	_post_choice.chosen.connect(start_on_the_isthmus)
	_post_choice.walks.connect(walk_the_isthmus)
	_day_end.new_war.connect(_choose_post)
	_day_end.next_day.connect(start_next_day)
	_day_end.switched.connect(take_post.bind("general"))
	_leader.answered.connect(_on_answered)
	_leader.marched.connect(_on_marched)
	_leader.pressed.connect(_press)
	_general.surrendered.connect(_surrender)
	_general.taken.connect(_become)
	_general.goes_over.connect(go_over_to)
	_corps.takes_corps.connect(take_corps)
	if OS.has_feature("template"):
		var here := OS.get_executable_path().get_base_dir()
		log_path = here.path_join("play-log.txt")
		history_path = here.path_join("history.txt")
		await _choose_the_graphics()
	if war == null:
		_choose_post()
	else:
		_begin()


## Before the first war, because the test needs a battlefield to look at.
func _choose_the_graphics() -> void:
	var graphics := Graphics.new(_daylight.get_node("Light"))
	add_child(graphics)
	var card := RenderingServer.get_video_adapter_name()
	if graphics.remember(card):
		return
	graphics.told.connect(_hud.announce)
	var somewhere := WarSession.start(TEST_SEED, "soldier", true)
	_battlefield.begin(somewhere)
	_eyes.begin(somewhere)
	_eyes.show_war(somewhere, 0.0)
	_daylight.show_haze(true)
	_daylight.cast_shadows_up_to(SHADOWS_IN_PERSON)
	_battlefield.show_still(somewhere, somewhere.player_spot())
	_battlefield.show_moving(somewhere, [], somewhere.player_spot(), SHOWN_IN_PERSON, true)
	await graphics.test(card, _eyes)


func _process(delta: float) -> void:
	if _isthmus != null:
		_hud.show_clock(IsthmusView.TIME, _isthmus.speed, _isthmus.is_paused)
	if war == null:
		return
	_hold_the_mouse(_in_first_person() and not war.is_paused() and not war.player_has_fallen() and not war.ending() and not _leader.has_a_panel_open() and not _causes.visible and not _automation.visible and not _hud.has_the_menu_open())
	_hud.show_only_the_clock(_holds_the_mouse)
	_looks_up = maxf(0.0, _looks_up - delta)
	_hud.show_the_bar(not _holds_the_mouse or _looks_up > 0.0)
	if _in_first_person():
		_lead_in_person()
	elif not _is_at_headquarters():
		_lead()
		_pan(delta)
	for alert in war.advance_within(delta, war_time_per_frame):
		_has_news = true
		if alert in FELL:
			_start_over(FELL[alert])
			continue
		if alert == "division_lost":
			_hear_who_is_left()
			continue
		_announce(alert)
		if alert == "order_arrived":
			if war.post() == "platoon_leader" and war.wire_cuts().is_empty():
				_sounds.play_own("telephone")
			war.set_paused(true)
			_leader.open_order()
		if alert == "battle_over":
			if not war.ending():
				# With nobody at the controls, the next day has already begun.
				_write_the_history()
				continue
			war.set_paused(true)
			_day_end.show_result(war)
	_pass_on_the_order()
	_hear_who_commands()
	_log.follow(war, delta, _sounds)
	_show_war(delta)


func _announce(alert: String) -> void:
	if alert == "point_lost":
		_hud.announce(WarText.points_lost(war.points_lost()))
		return
	if alert == "division_in_trouble":
		_hud.announce(WarText.corps_troubles(war.corps(), war.unix_time()))
		return
	if alert == "corps_in_trouble":
		_hud.announce(WarText.army_troubles(war.army(), war.unix_time()))
		return
	if alert == "air_support_asked_for":
		_hud.announce(WarText.air_requests(war.corps_air().requests, war.corps().points))
		return
	if alert == "good_to_fly":
		_hud.announce(WarText.flying_weather(war.flying_weather(), war.unix_time()))
		return
	if alert == "army_answered":
		_hud.announce(WarText.army_answer(war.corps()))
		return
	if alert == "directed" and war.is_corps_general():
		_hud.announce("%s has a new Order for your corps." % war.corps().army.name)
		return
	if alert == "directed" and war.is_army_general():
		_hud.announce("%s has a new Order for your army." % war.army().supreme_commander.name)
		return
	if alert in ["lost_the_corps", "lost_the_army"] and not war.reloads():
		_save_over_this_war()
	if alert == "trouble_reported":
		_hud.announce(WarText.troubles(war.troubles()))
		return
	if alert == "told_to_fire":
		_hud.announce(WarText.told_to_fire(war.duty()))
		return
	if alert == "shot_at" and war.post() in ["squad_leader", "soldier"]:
		_hud.announce(SQUAD_SHOT_AT)
		return
	if war.post() != "soldier":
		_hud.announce(ALERTS[alert])
		return
	_hud.announce(SOLDIER_ALERTS.get(alert, ALERTS[alert]))
	if alert == "job_given":
		_hud.announce(WarText.job(war.duty(), war.player_place()))


## Tells a soldier when their Squad Leader wants something else of the squad.
func _pass_on_the_order() -> void:
	if war.post() != "soldier" or war.player_has_fallen():
		return
	var duty := war.duty()
	var place: Vector2i = duty.get("to", Vector2i.ZERO)
	var order := [duty.task, place.snappedi(A_NEW_PLACE)]
	if order != _order_told:
		_order_told = order
		_hud.announce("Your Squad Leader: " + WarText.squad_order(duty, war.player_place()))


## Tells the player who has come or gone among those above them, and what their division is called now.
func _hear_who_commands() -> void:
	var hour := war.unix_time() / 3600
	if war.sectors() == 1 or hour == _heard_at:
		return
	_heard_at = hour
	var divisions := war.divisions_now()
	if divisions == _divisions:
		return
	# Whoever is above the divisions learns it from the Reports.
	var news := "" if _knows_only_reports() else WarText.who_commands_now(_divisions, divisions, war.division(), war.is_general())
	_divisions = divisions
	WarText.begin(war)
	if war.is_general():
		_general.name_the_generals()
	if news:
		_hud.announce(news)


## What the player is told, and how things stand at that moment.
func _note(message: String) -> void:
	_log.tell("Told: " + message)
	if war != null:
		_log.look(war, _sounds)


## In first person the mouse belongs to the player's eyes and rifle, whatever is under it.
func _input(event: InputEvent) -> void:
	if not event is InputEventMouseMotion:
		_has_news = true
	if not _holds_the_mouse or not event is InputEventMouse:
		return
	get_viewport().set_input_as_handled()
	if event is InputEventMouseMotion:
		_eyes.turn((event as InputEventMouseMotion).screen_relative)
		return
	var click := event as InputEventMouseButton
	if click.button_index == MOUSE_BUTTON_LEFT and click.pressed:
		_eyes.fire(war)
	elif click.button_index == MOUSE_BUTTON_RIGHT:
		_eyes.over_the_sights = click.pressed
	elif click.button_index == MOUSE_BUTTON_MIDDLE and click.pressed and war.post() != "soldier":
		_send_squads(war.send_squad)
	elif click.button_index == MOUSE_BUTTON_WHEEL_UP and click.pressed:
		war.set_sight(true)
	elif click.button_index == MOUSE_BUTTON_WHEEL_DOWN and click.pressed:
		war.set_sight(false)


func _unhandled_input(event: InputEvent) -> void:
	var drag := event as InputEventMouseMotion
	if drag and drag.button_mask & MOUSE_BUTTON_MASK_MIDDLE and war != null and _is_seen_from_above():
		var metres := _camera.size / get_viewport().get_visible_rect().size.y
		_look_around(-drag.relative * metres)
		return
	if war == null or not event.is_pressed() or event.is_echo():
		return
	if event is InputEventKey:
		_press((event as InputEventKey).keycode)
	elif event is InputEventMouseButton and _is_seen_from_above():
		match (event as InputEventMouseButton).button_index:
			MOUSE_BUTTON_RIGHT:
				_send_squads(war.send_squad)
			MOUSE_BUTTON_WHEEL_UP:
				_zoom(1.0 / ZOOM_STEP)
			MOUSE_BUTTON_WHEEL_DOWN:
				_zoom(ZOOM_STEP)


## Starts the battle for Summa by itself, where the checks play every Post.
func start_war(post: String, reloads: bool) -> void:
	var chance := randi()
	_start(WarSession.start(chance, post, reloads), chance)


## Starts the war on the whole Isthmus on 30 November 1939, in this division, and in its main line or in the
## group that covers it.
func start_on_the_isthmus(post: String, reloads: bool, division: int, in_the_main_line: bool) -> void:
	var chance := randi()
	_start(WarSession.start_on_the_isthmus(chance, post, reloads, division, in_the_main_line), chance)


func _start(new_war: WarSession, chance: int) -> void:
	war = new_war
	_squad = FIRST_SQUAD
	_leads_in_person = false
	war.set_paused(true)
	_begin()
	_log.tell("A new war from the number %d, Sectors: %d" % [chance, war.sectors()])


## The player becomes the general of another division in the same war.
func go_over_to(division: int) -> void:
	if division == war.division():
		return
	war.go_over_to(division)
	_begin()
	_hud.announce("You are %s now." % WarText.commander(war.own_forces().general))


## The player leads this corps from now on, and the AI the one before.
func take_corps(corps: String) -> void:
	war.take_corps(corps)
	_begin()
	_hud.announce("You are %s now." % WarText.commander(war.corps().general))


func start_next_day() -> void:
	_write_the_history()
	var is_someone_else := war.next_day()
	if war.winner():
		_day_end.show_result(war)
	elif is_someone_else:
		_start_over("You have lost your Post.")
	else:
		_begin()


## Takes over another Post in the same battle.
func take_post(post: String) -> void:
	if war == null or not post in _open_posts():
		return
	_become(post, war.own_platoon(), _squad_for(post))


## Becomes the leader of any platoon or squad, or the Branch General.
func _become(post: String, platoon: Vector2i, squad: int) -> void:
	war.take(post, platoon, squad)
	if post in ["squad_leader", "soldier"]:
		_squad = war.own_squad()
	_begin()
	_hud.announce(TAKEN[post] % WarText.general if "%s" in TAKEN[post] else TAKEN[post])


## The Posts that the player can take over now, in the order that Tab goes through them.
func _open_posts() -> Array[String]:
	return POSTS.filter(func(post: String) -> bool: return war.can_take(post, war.own_platoon(), _squad_for(post)))


## The squad in which the player takes this Post: the one that the Platoon Leader has chosen, or the one that
## the player was in last. If nobody there can have it, the first one where someone can.
func _squad_for(post: String) -> int:
	var wanted := _squad
	if war.post() == "platoon_leader" and _leader.chosen_squads.size() == 1:
		wanted = _leader.chosen_squads[0]
	for squad: int in [wanted, 0, 1, 2, 3]:
		if war.can_take(post, war.own_platoon(), squad):
			return squad
	return wanted


func _take_the_next_post() -> void:
	var open := _open_posts()
	for step in range(1, POSTS.size()):
		var post := POSTS[(POSTS.find(war.post()) + step) % POSTS.size()]
		if post in open:
			take_post(post)
			return


## The player is someone else in the same Post, because of this.
func _start_over(why: String) -> void:
	if war.post() in ["squad_leader", "soldier"]:
		_squad = war.own_squad()
	_begin()
	if war.is_general():
		_hud.announce(REPLACED_GENERAL % why)
	elif war.post() == "soldier":
		_hud.announce(REPLACED_SOLDIER % why)
	else:
		_hud.announce(REPLACED % [why, LEADERS[war.post()]])
	if not war.reloads():
		_save_over_this_war()


## Death is permanent, so an earlier save of this war must not bring anyone back. Saves of other wars stay.
func _save_over_this_war() -> void:
	if not FileAccess.file_exists(save_path):
		return
	var text := FileAccess.get_file_as_string(save_path)
	var error := FileAccess.get_open_error()
	if error == OK and war.is_saved_in(text):
		error = SaveFile.write(save_path, war.save())
	if error != OK:
		_hud.announce("The war wasn't saved: %s." % error_string(error))


func _surrender() -> void:
	if not war.can_surrender():
		_hud.announce("Nobody can surrender in the last minute of a day.")
		return
	var division := war.division()
	war.surrender()
	if war.division() != division:
		_hear_who_is_left(SURRENDERED)
		return
	if division >= 0:
		_hud.announce(SURRENDERED)
		return
	war.set_paused(true)
	_day_end.show_result(war)


## The player's division is gone, and they are the general of another one.
func _hear_who_is_left(why: String = ALERTS.division_lost) -> void:
	_begin()
	_hud.announce("%s You are %s now, and nobody knows you there yet." % [why, WarText.commander(war.own_forces().general)])
	if not war.reloads():
		_save_over_this_war()


## No war goes on there. Escape leads back to the choice of a Post.
func walk_the_isthmus() -> void:
	_post_choice.hide()
	_battlefield.hide()
	_isthmus = IsthmusView.new(_daylight)
	_isthmus.sounded.connect(_sounds.play_own)
	_isthmus.told.connect(_hud.announce)
	_isthmus.left.connect(_choose_post)
	add_child(_isthmus)
	_hud.show_a_walk()
	_sounds.begin_a_walk()


func _leave_the_isthmus() -> void:
	if _isthmus != null:
		_isthmus.queue_free()
		_isthmus = null
		_battlefield.show()


func toggle_pause() -> void:
	if _isthmus != null:
		_isthmus.is_paused = not _isthmus.is_paused
	if _can_play():
		war.set_paused(not war.is_paused())


func play_at(speed: int) -> void:
	if _isthmus != null:
		_isthmus.go_at(speed)
	if _can_play():
		war.set_speed(speed)
		war.set_paused(false)


## Everything that has happened, and why. Time stands still meanwhile.
func show_causes() -> void:
	if war != null:
		_causes.open(war)


## Who acts by themselves. Time stands still meanwhile.
func show_automation() -> void:
	if war != null:
		_automation.open(war)


func save_war() -> void:
	if war == null:
		return
	_write_the_history()
	var error := SaveFile.write(save_path, war.save())
	if error == OK:
		_hud.announce("War saved.")
	else:
		_hud.announce("The war wasn't saved: %s." % error_string(error))


func _write_the_history() -> void:
	if war == null or history_path.is_empty():
		return
	var error := SaveFile.write(history_path, WarText.history(war))
	if error != OK:
		push_error("The history wasn't written: %s." % error_string(error))


func load_war() -> void:
	if not FileAccess.file_exists(save_path):
		_hud.announce("There is no saved war yet.")
		return
	var text := FileAccess.get_file_as_string(save_path)
	var error := FileAccess.get_open_error()
	if error != OK:
		_hud.announce("The saved war can't be opened: %s." % error_string(error))
		return
	if war != null and not war.reloads() and war.is_saved_in(text):
		_hud.announce("Death is permanent in this war, so you can't go back in it.")
		return
	var loaded := WarSession.start(0, "platoon_leader", true)
	var problem := loaded.load(text)
	if problem:
		_hud.announce("The saved war can't be opened. " + problem)
		return
	war = loaded
	_begin()
	_hud.announce("War loaded and paused.")


func _press(key: Key) -> void:
	_log.tell("Pressed " + OS.get_keycode_string(key))
	if _causes.visible:
		if key in [KEY_F6, KEY_ESCAPE]:
			_causes.close()
		return
	if _automation.visible:
		if key in [KEY_F7, KEY_ESCAPE]:
			_automation.close()
		return
	match key:
		KEY_F6:
			show_causes()
		KEY_F7:
			show_automation()
		KEY_SPACE when _moves_in_person() and not war.is_paused():
			war.jump()
		KEY_SPACE, KEY_ENTER:
			toggle_pause()
		KEY_EQUAL, KEY_KP_ADD:
			_change_speed(1)
		KEY_MINUS, KEY_KP_SUBTRACT:
			_change_speed(-1)
		KEY_F5:
			save_war()
		KEY_F9:
			load_war()
		KEY_TAB:
			_take_the_next_post()
	if war.is_general():
		_press_as_general(key)
		return
	if war.is_corps_general():
		_press_as_corps_general(key)
		return
	if war.is_army_general():
		_press_as_army_general(key)
		return
	if key == KEY_O and _holds_the_mouse and (_looks_up == 0.0 or war.post() == "soldier"):
		_look_up()
		return
	if war.player_has_fallen() or war.ending() or war.post() == "soldier" and key in LEADERS_KEYS:
		return
	match key:
		KEY_1, KEY_2, KEY_3, KEY_4, KEY_5:
			_leader.choose(key - KEY_1)
			_look_up()
		KEY_6:
			_leader.choose(-1)
			_look_up()
		KEY_F:
			for squad in _present_chosen_squads():
				war.call_squad(squad)
		KEY_C:
			_keep_down_or_open_fire()
		KEY_G:
			_hunt_a_tank()
		KEY_V when _in_first_person():
			if not _eyes.rest(war):
				_hud.announce("Stand still in a trench, in a bunker or next to a tree to rest your weapon.")
		KEY_V:
			_follows = true
		KEY_H:
			_leader.show_or_hide_keys()
		KEY_I:
			_leader.show_or_hide_squads()
		KEY_Q when not _in_first_person():
			_send_squads(war.send_squad)
		KEY_PERIOD:
			_send_squads(war.send_squad)
		KEY_T:
			_send_squads(war.attack_with)
		KEY_E when not _in_first_person():
			_hold_or_open_fire()
		KEY_COMMA:
			_hold_or_open_fire()
		KEY_R:
			war.reload()
		KEY_X:
			war.crouch(not war.crouches())
		KEY_Z:
			war.lie_down(not war.lies())
		KEY_7:
			war.bandage()
		KEY_Y:
			war.take_weapon()
		KEY_U:
			war.take_rounds()
		KEY_K when war.post() == "platoon_leader":
			_judge(true)
		KEY_L when war.post() == "platoon_leader":
			_judge(false)
		KEY_J when _in_first_person():
			_eyes.throw_grenade(war)
		KEY_B when _in_first_person():
			_eyes.through_binoculars = not _eyes.through_binoculars
		KEY_P when war.post() == "platoon_leader":
			_leads_in_person = not _leads_in_person
			_choose_the_view()
		KEY_N:
			_leader.open_report()
		KEY_M:
			_leader.show_or_hide_map()
		KEY_O:
			_leader.open_order()
			war.set_paused(true)


func _press_as_corps_general(key: Key) -> void:
	match key:
		KEY_N:
			_corps.show_the_next_tab()
		KEY_1, KEY_2, KEY_3, KEY_4, KEY_5, KEY_6, KEY_7, KEY_8, KEY_9, KEY_0:
			_corps.press_number(Ui.KEYS_IN_A_ROW.find(key))
		KEY_H:
			_corps.pick_for(CorpsScreen.HOLD)
		KEY_A:
			_corps.pick_for(CorpsScreen.ATTACK)
		KEY_R:
			_corps.pick_for(CorpsScreen.RELIEVE)
		KEY_W:
			_corps.pick_for(CorpsScreen.WAIT)
		KEY_T:
			_corps.press_for_aircraft("interdiction")
		KEY_F:
			_corps.press_for_aircraft("airfield_attack")
		KEY_G:
			_corps.press_for_aircraft("close_support")
		KEY_V:
			_corps.press_for_aircraft("air_patrol")
		KEY_I:
			_corps.press_for_aircraft("interception")
		KEY_L:
			_corps.press_for_aircraft("reconnaissance")
		KEY_S:
			_corps.press_for_aircraft("supply_drop")
		KEY_U:
			AirDesk.automate(war)
		KEY_ESCAPE:
			_corps.pick_for("")


func _press_as_army_general(key: Key) -> void:
	match key:
		KEY_N:
			_army.show_the_next_tab()
		KEY_1, KEY_2, KEY_3, KEY_4, KEY_5, KEY_6, KEY_7, KEY_8, KEY_9, KEY_0:
			_army.press_number(Ui.KEYS_IN_A_ROW.find(key))
		KEY_H:
			_army.pick_for(ArmyScreen.HOLD)
		KEY_A:
			_army.pick_for(ArmyScreen.ATTACK)
		KEY_ESCAPE:
			_army.pick_for("")


func _press_as_general(key: Key) -> void:
	match key:
		KEY_N:
			_general.show_the_next_tab()
		KEY_1, KEY_2, KEY_3, KEY_4, KEY_5, KEY_6, KEY_7, KEY_8, KEY_9:
			_general.choose(key - KEY_1)
		KEY_F1, KEY_F2, KEY_F3, KEY_F4:
			_general.show_level(key - KEY_F1)
		KEY_D:
			_general.pick_a_place_for("defend")
		KEY_A:
			_general.pick_a_place_for("attack")
		KEY_W:
			_general.pick_a_place_for("withdraw_to")
		KEY_P:
			_general.pick_a_place_for("patrol")
		KEY_G:
			_general.pick_a_place_for(GeneralScreen.GUNS)
		KEY_F:
			_general.press(GeneralScreen.FORT)
		KEY_B:
			_general.press(GeneralScreen.BURN)
		KEY_K:
			_general.press(GeneralScreen.BUNKER)
		KEY_M:
			_general.press(GeneralScreen.MEND)
		KEY_T:
			_general.press(GeneralScreen.STRIKE)
		KEY_V:
			_general.press(GeneralScreen.FIGHTERS)
		KEY_L:
			_general.press(GeneralScreen.SCOUTS)
		KEY_S:
			_general.press(GeneralScreen.SUPPLIES)
		KEY_R:
			_general.press_for_relief()
		KEY_U when WarText.is_the_isthmus:
			AirDesk.automate(war)
		KEY_ESCAPE:
			_general.pick_a_place_for("")


func _hunt_a_tank() -> void:
	var squads := _present_chosen_squads()
	if squads.is_empty():
		return
	var ready := squads.filter(func(squad: int) -> bool: return war.cannot_hunt(squad).is_empty())
	if ready.is_empty():
		_hud.announce(NO_HUNT[war.cannot_hunt(squads[0])])
		return
	for squad: int in ready:
		war.hunt_tank(squad)
	_hud.announce("Two men will go after the nearest tank. They wait in cover until it is within 45 m.")


## The chosen squads keep down, or open fire if all of them are down already.
func _keep_down_or_open_fire() -> void:
	var squads := _present_chosen_squads()
	var down := not squads.all(war.is_down)
	for squad in squads:
		war.keep_down(squad, down)


## The chosen squads hold their fire, or stop holding it if all of them do already.
func _hold_or_open_fire() -> void:
	var squads := _present_chosen_squads()
	var holds := not squads.all(war.is_holding_fire)
	for squad in squads:
		war.hold_fire(squad, holds)


## Praises or blames whoever leads the chosen squad.
func _judge(praises: bool) -> void:
	if _present_chosen_squads().size() != 1:
		_hud.announce("Choose one squad with 1-5 first.")
		return
	var squad := _present_chosen_squads()[0]
	if not war.can_judge(squad):
		_hud.announce("You have had your say about this squad today.")
		return
	war.judge_squad_leader(squad, praises)
	_hud.announce("You have %s the leader of squad %d." % ["praised" if praises else "blamed", squad + 1])


## Sends the chosen squads to where the mouse points, or to where the player looks in first person.
func _send_squads(command: Callable) -> void:
	var to := _eyes.looked_at() if _in_first_person() else _under_mouse()
	if to == Vector2.INF:
		_hud.announce("Look at the ground where your men should go.")
		return
	for squad in _present_chosen_squads():
		command.call(squad, _spot_for(squad, to))


## From 0 to 1, where 1 is right next to the player.
func _shell_bursts_beside(near: float) -> void:
	if _in_first_person():
		_eyes.is_shaken(near)
		_under_fire.throws_snow(near)
		_sounds.ring(near)


func _moves_in_person() -> bool:
	var is_a_general := war.is_general() or war.is_corps_general() or war.is_army_general()
	return not is_a_general and _in_first_person() and not war.player_has_fallen() and not war.ending()


func _in_first_person() -> bool:
	return war.post() in ["squad_leader", "soldier"] or war.post() == "platoon_leader" and _leads_in_person


func _is_seen_from_above() -> bool:
	return war.post() == "platoon_leader" and not _leads_in_person


func _hold_the_mouse(holds: bool) -> void:
	if holds == _holds_the_mouse:
		return
	_holds_the_mouse = holds
	_eyes.over_the_sights = false
	Input.mouse_mode = Input.MOUSE_MODE_CAPTURED if holds else Input.MOUSE_MODE_VISIBLE


func _look_up() -> void:
	_looks_up = LOOKS_THEM_UP_FOR
	_has_news = true


## Whether the compass, the clock and the Order show in first person.
func _shows_everything() -> bool:
	return _looks_up > 0.0 or not _holds_the_mouse


## Goes to the player's own eyes, or above the Battlefield.
func _choose_the_view() -> void:
	var in_person := _in_first_person()
	if in_person:
		_eyes.begin(war)
		_eye_level.begin(war)
		_look_up()
	else:
		_camera.make_current()
	_daylight.show_haze(in_person)
	_eye_level.visible = in_person
	_under_fire.visible = false
	_snow.visible = in_person
	_hud.place_messages(BELOW_THE_COMPASS if in_person else 0.0, 0.0)


func _choose_post() -> void:
	_leave_the_isthmus()
	_hold_the_mouse(false)
	_sounds.fall_silent()
	war = null
	_eye_level.hide()
	_under_fire.hide()
	_day_end.hide()
	_leader.hide()
	_general.hide()
	_corps.hide()
	_army.hide()
	_hud.show_a_war(false)
	_hud.show_only_the_clock(false)
	_hud.show_the_bar(true)
	_post_choice.show()


## Whether the player commands from the map, and nobody's eyes.
func _is_at_headquarters() -> bool:
	return war.is_general() or _knows_only_reports()


## Whether the player knows nothing but what the generals under them write.
func _knows_only_reports() -> bool:
	return war.is_corps_general() or war.is_army_general()


func _begin() -> void:
	_leave_the_isthmus()
	_hud.show_a_war(true)
	war.is_drawn()
	WarText.begin(war)
	_divisions = war.divisions_now()
	_heard_at = war.unix_time() / 3600
	_battlefield.begin(war)
	if log_path and not _log.path:
		var error := _log.open(log_path)
		if error != OK:
			_hud.announce("The play log can't be written: %s." % error_string(error))
	_post_choice.hide()
	_day_end.hide()
	_order_told = []
	_leader.visible = not _is_at_headquarters()
	_general.visible = war.is_general()
	_corps.visible = war.is_corps_general()
	_army.visible = war.is_army_general()
	_battlefield.visible = not _is_at_headquarters()
	_hud.has_a_front(war.sectors() > 1 and not _knows_only_reports())
	if war.is_general():
		_general.begin(war, _battlefield.walk)
	elif war.is_corps_general():
		_corps.begin(war, _battlefield.walk)
	elif war.is_army_general():
		_army.begin(war, _battlefield.walk)
	else:
		_follows = true
		# A new seat starts where the camera wants to be, without gliding over from the last one.
		_ahead = _ahead_of_the_player()
		_leader.begin(war, _battlefield.walk)
	_choose_the_view()
	_sounds.begin(war)
	_has_news = true
	_show_war(0.0)
	if war.ending():
		_day_end.show_result(war)


func _on_answered() -> void:
	war.set_paused(false)


func _on_marched(to: Vector2i) -> void:
	if war.is_fighting():
		_hud.announce("You can't march off in the middle of a fight. Run back with WASD to get away.")
		return
	war.march(to)
	_hud.announce(MARCHES[war.post()] % WarText.where(to))


## Time stands still while the Order waits for an answer, and once the day is over.
func _can_play() -> bool:
	return war != null and not war.ending() and not _leader.waits_for_an_answer()


func _change_speed(by: int) -> void:
	var speeds := WarSession.speeds()
	var index := clampi(speeds.find(war.speed()) + by, 0, speeds.size() - 1)
	play_at(speeds[index])


func _lead() -> void:
	var run := Vector2.ZERO
	for key in RUN_KEYS:
		if Input.is_physical_key_pressed(key):
			run += RUN_KEYS[key]
	war.walk(run.normalized().rotated(SCREEN_TO_GROUND))
	_choose_the_gait()
	var over_a_panel := get_viewport().gui_get_hovered_control() != null
	if Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT) and not war.is_paused() and not over_a_panel:
		war.shoot(_under_mouse())


## Ctrl walks and Shift sprints. Over the sights, Shift only holds the player's breath.
func _choose_the_gait() -> void:
	var sprints := Input.is_physical_key_pressed(KEY_SHIFT) and not _eyes.over_the_sights
	war.go_at(Input.is_physical_key_pressed(KEY_CTRL) or _eyes.over_the_sights, sprints)


## Runs where the player looks. The mouse turns them in `_input`.
func _lead_in_person() -> void:
	var run := Vector2.ZERO
	for key in RUN_KEYS:
		if Input.is_physical_key_pressed(key):
			run += RUN_KEYS[key]
	war.walk(_eyes.way(run.normalized()))
	_choose_the_gait()
	war.lean(float(Input.is_physical_key_pressed(KEY_E)) - float(Input.is_physical_key_pressed(KEY_Q)))
	_eyes.holds_breath = Input.is_physical_key_pressed(KEY_SHIFT)
	if _holds_the_mouse and war.is_automatic() and Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT):
		_eyes.fire(war)


func _present_chosen_squads() -> Array[int]:
	var present := war.squad_strengths().size()
	return _leader.chosen_squads.filter(func(squad: int) -> bool: return squad < present)


## Several squads sent to one spot line up side by side.
func _spot_for(squad: int, target: Vector2) -> Vector2:
	var squads := _present_chosen_squads()
	var place := squads.find(squad) - (squads.size() - 1) / 2.0
	return target + war.along_the_line() * place * 27.0


## Where the mouse points at the ground, as x and z.
func _under_mouse() -> Vector2:
	var mouse := get_viewport().get_mouse_position()
	var from := _camera.project_ray_origin(mouse)
	var along := _camera.project_ray_normal(mouse)
	var ground := Vector3.ZERO
	# The hills are gentle, so each try comes much closer.
	for _try in 6:
		var height := WarSession.ground_height(Vector2(ground.x, ground.z))
		ground = from + along * ((height - from.y) / along.y)
	return Vector2(ground.x, ground.z)


## The arrow keys move the camera away from the Platoon Leader. Nobody moves with it.
func _pan(delta: float) -> void:
	if _leader.uses_the_arrow_keys():
		return
	var way := Vector2.ZERO
	for key in PAN_KEYS:
		if Input.is_physical_key_pressed(key):
			way += PAN_KEYS[key]
	if way:
		_look_around(way.normalized() * PANS * delta * _camera.size)


## Moves the camera over the ground, by metres to the right and down the screen.
func _look_around(by: Vector2) -> void:
	_follows = false
	# The camera looks down at an angle, so the ground is longer than it looks from top to bottom.
	by.y /= CAMERA_SIDE.y
	var place := WarSession.place_under(_looks_at + by.rotated(SCREEN_TO_GROUND))
	_looks_at = WarSession.drawn_at(place.clamp(WarSession.map_bounds().position, WarSession.map_bounds().end))


func _zoom(by: float) -> void:
	_camera.size = clampf(_camera.size * by, SHOWS_LEAST, SHOWS_MOST)


## Where the camera that follows looks to, seen from the player.
func _ahead_of_the_player() -> Vector2:
	return war.along_the_line().rotated(-PI / 2.0) * LOOK_AHEAD


func _show_war(delta: float) -> void:
	if not _is_at_headquarters():
		_measure_from_closer(war.player_spot() if _in_first_person() or _follows else _looks_at)
	_rested += delta
	if _has_news or _rested >= screens_rest_for:
		_has_news = false
		_rested = 0.0
		_bring_the_screens_up_to_date()
	if not _is_at_headquarters():
		_show_the_battlefield(delta)


func _bring_the_screens_up_to_date() -> void:
	var time := war.unix_time()
	var weather := war.weather()
	_daylight.show_weather(war.daylight(), weather)
	_daylight.show_time(time)
	IsthmusPicture.freeze(war.ice())
	_battlefield.light_up(_daylight.on_everything(), _daylight.haze())
	_battlefield.sight = _daylight.sight()
	_hud.show_clock(time, war.speed(), war.is_paused())
	_hud.show_weather(weather)
	if war.sectors() > 1:
		var waited := war.longest_wait()
		_log.longest_wait = maxf(_log.longest_wait, waited)
		_hud.show_the_front(WarText.whole_front(war), waited)
	_hud.offer_the_posts(war.post(), _open_posts())
	if war.is_general():
		_general.show_war()
		_hud.place_messages(_general.map_from() - Ui.BAR, Desk.DOCK_WIDTH)
		return
	if war.is_corps_general():
		_corps.show_war()
		_hud.place_messages(_corps.map_from() - Ui.BAR, Desk.DOCK_WIDTH)
		return
	if war.is_army_general():
		_army.show_war()
		_hud.place_messages(_army.map_from() - Ui.BAR, Desk.DOCK_WIDTH)
		return
	_leader.show_war(_in_first_person(), _shows_everything())
	_battlefield.show_still(war, war.player_spot() if _in_first_person() or _follows else _looks_at)


func _show_the_battlefield(delta: float) -> void:
	var in_person := _in_first_person()
	if in_person:
		_eyes.show_war(war, delta)
		_eye_level.show_war(war, _eyes, delta, _shows_everything())
		_under_fire.show_war(war, delta)
		_battlefield.show_moving(war, _present_chosen_squads(), war.player_spot(), SHOWN_IN_PERSON, true)
		_daylight.cast_shadows_up_to(SHADOWS_IN_PERSON)
		_snow.fall(_eyes.position, _daylight.on_everything(), war.is_paused(), war.weather())
		_sounds.listen(_eyes.global_transform)
		_sounds.hear(war, _battlefield, delta)
		return
	# It closes a tenth of the gap each sixtieth of a second, at every frame rate, and holds while paused.
	if not war.is_paused():
		_ahead = _ahead.lerp(_ahead_of_the_player(), 1.0 - pow(0.9, 60.0 * delta))
	if _follows:
		_looks_at = war.player_spot() + _ahead
	_battlefield.show_moving(war, _present_chosen_squads(), _looks_at, _camera.size, false)
	_aim_the_camera()
	_sounds.listen(Transform3D(_camera.basis, _on_the_ground(_looks_at) + Vector3.UP * _camera.size * HEARS_FROM))
	_sounds.hear(war, _battlefield, delta)


## On the Isthmus everything is drawn from a point near what the player looks at, which moves on with it.
func _measure_from_closer(looked_at: Vector2) -> void:
	var by := _battlefield.come_closer(war, looked_at)
	if by != Vector2.ZERO:
		_looks_at += by
		_eyes.move_along(by)
		_snow.restart()
		# What stands still has to be drawn in its new place at once.
		_has_news = true


func _aim_the_camera() -> void:
	var away := CAMERA_AWAY + _camera.size * AWAY_FOR_A_METRE
	_camera.position = _on_the_ground(_looks_at) + CAMERA_SIDE * away
	_camera.far = away * 2.5
	_daylight.cast_shadows_up_to(away + _camera.size * 1.5)


func _on_the_ground(spot: Vector2) -> Vector3:
	return Vector3(spot.x, WarSession.ground_height(spot), spot.y)
