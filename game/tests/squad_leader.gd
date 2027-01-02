extends "res://tests/playtest.gd"
## Fights in first person as a Squad Leader, becomes the leader of the platoon, and takes over someone else's.


func _init() -> void:
	# The third squad sees Soviets on the first day.
	war_seed = 4


func play() -> void:
	await begin_in_summa("squad_leader")
	var war: WarSession = game.war
	var eyes: FirstPerson = game.get_node("FirstPerson")
	check(war.post() == "squad_leader" and eyes.is_current(), "a Squad Leader sees through their own eyes")
	await press_key(KEY_I)
	await frames(3)
	check(_carried_is_clear(), "with what they carry clear of their squad")
	check(war.order().shouted and reads(WarText.squad_order(war.order(), war.player_place())), "the Platoon Leader shouts the first Order")
	await press_button("Obey")
	check(war.answer_given() == "obey" and not war.is_paused(), "answering starts the day")

	var heading := eyes.heading
	await _look(Vector2(-300.0, 0.0))
	check(angle_difference(heading, eyes.heading) > 0.3, "the mouse turns the player to the left")
	var start := war.player_spot()
	await press_key(KEY_W)
	await frames(60)
	await release_key(KEY_W)
	var ran := war.player_spot() - start
	check(ran.length() > 1.0 and ran.normalized().dot(eyes.way(Vector2.UP)) > 0.95, "W runs where the player looks")
	await frames(20)

	var full := war.magazine()
	check(war.rounds() == full and shows([full, full], game._eye_level._rifle), "the rifle is loaded")
	var sounds: Sounds = game._sounds
	await _click(MOUSE_BUTTON_LEFT)
	check(war.rounds() == full - 1 and shows([full - 1, full], game._eye_level._rifle), "a click fires one of them")
	await _click(MOUSE_BUTTON_LEFT)
	check(war.rounds() == full - 1, "the bolt has to be worked before the next")
	check(sounds.heard["rifle"] == 1 and sounds.heard["bolt"] == 1, "the shot and the bolt are heard once each")
	check(sounds.heard["step"] > 1, "and so were the player's steps")
	while war.rounds() > 0:
		await frames(10)
		await _click(MOUSE_BUTTON_LEFT)
	check(war.is_loading(), "a new clip has to be loaded after the last")
	await _until(func() -> bool: return war.rounds() == full)
	check(war.rounds() == full, "the clip fills the magazine")
	check(sounds.heard["clip"] == 1, "and is heard once")
	await _click(MOUSE_BUTTON_LEFT)
	await _until(func() -> bool: return war.seconds_until_ready() == 0.0)
	await press_key(KEY_R)
	check(war.is_loading() and war.seconds_until_ready() < 2.0, "R fills up single rounds")

	await _until(func() -> bool: return war.seconds_until_ready() == 0.0)
	var grenades := war.grenades()
	await press_key(KEY_J)
	check(war.grenades() == grenades - 1 and reads(WarText.grenades(grenades - 1)), "J throws a grenade")
	await _until(func() -> bool: return war.seconds_until_ready() == 0.0)
	await _walk_to_a_cache(war, eyes)
	check(war.found().cache and reads(WarText.ARMS[war.found().arm]), "a bunker has a cache")
	var there: String = war.found().arm
	await press_key(KEY_Y)
	check(war.arm() == there and war.grenades() > grenades - 1 and reads(WarText.ARMS[there]), "Y takes the weapon and all the rest")
	check(war.found().arm == "m27" and not war.found().more, "and leaves the rifle there")
	await _until(func() -> bool: return war.seconds_until_ready() == 0.0)
	var loaded := war.rounds()
	await _hold(MOUSE_BUTTON_LEFT, true)
	await frames(30)
	await _hold(MOUSE_BUTTON_LEFT, false)
	check(war.rounds() < loaded - 1, "it goes on firing while the button is down")
	await _until(func() -> bool: return war.seconds_until_ready() == 0.0)
	await press_key(KEY_Y)
	check(war.arm() == "m27" and war.rounds() == full, "the rifle can be taken back")
	await _until(func() -> bool: return war.seconds_until_ready() == 0.0)

	await _hold(MOUSE_BUTTON_RIGHT, true)
	check(eyes.over_the_sights and war.sways(true, false) < war.sways(false, false), "the right button brings up the sights, which sway less")
	await _check_the_aim(war, eyes)
	await _hold(MOUSE_BUTTON_RIGHT, false)
	check(not eyes.over_the_sights, "letting go lowers them")
	var sways := war.sways(true, false)
	await press_key(KEY_X)
	await frames(10)
	check(war.crouches() and war.sways(true, false) < sways, "crouching is steadier")
	await press_key(KEY_X)
	await _check_the_moves(war, eyes)
	await _check_the_screen(war)
	await press_key(KEY_B)
	await frames(60)
	check(eyes.fov < 15.0, "binoculars bring everything closer")
	var rounds := war.rounds()
	await _click(MOUSE_BUTTON_LEFT)
	check(war.rounds() == rounds, "nobody shoots through binoculars")
	await press_key(KEY_B)
	await frames(60)

	var others := war.squad_transforms(0)
	var own := war.own_squad()
	eyes.pitch = -0.05
	await frames(2)
	await press_key(KEY_PERIOD)
	check(war.squad_transforms(0).size() == others.size(), "the other squads aren't theirs to command")
	await press_key(KEY_COMMA)
	await _until(func() -> bool: return war.is_holding_fire(own))
	check(war.is_holding_fire(own), "Comma has the squad hold its fire")
	eyes.pitch = 1.0
	await frames(2)
	var places := war.squad_places()
	var said: String = game._hud._message.text
	await press_key(KEY_T)
	check(war.squad_places() == places and game._hud._message.text != said, "nobody is sent into the sky")

	var can_hunt := war.cannot_hunt(own).is_empty()
	said = game._hud._message.text
	await press_key(KEY_G)
	check((war.hunters(own) > 0) == can_hunt and game._hud._message.text != said, "G sends men after a tank if there is one, and tells about it")

	await press_key(KEY_M)
	var map: SituationMap = game.get_node("LeaderScreen")._map
	check(_shows_everyone(map), "the map is wide enough for the whole platoon")
	check(map.is_visible_in_tree() and map._marks.size() == 4, "the map shows the Platoon Leader and the three other squads")
	check(map._enemies == war.enemies_known_here() and map._points.is_empty(), "and the enemies whom the platoon saw, but no Strategic Points")
	await press_key(KEY_M)

	await press_key(KEY_N)
	await press_button("More")
	var losses := war.squad_losses()
	await press_button("We are holding")
	check(war.reports()[-1].is_lie and war.reports()[-1].written_losses == losses + 1, "a Report to the Platoon Leader can be a lie")

	await press_key(KEY_TAB)
	check(war.post() == "soldier" and war.own_squad() == own, "Tab goes on to a soldier of the same squad")
	await press_key(KEY_TAB)
	check(war.post() == "general", "and then to the General")
	var time := war.unix_time()
	await press_key(KEY_TAB)
	check(war.post() == "platoon_leader" and war.unix_time() == time, "and then to the Platoon Leader")
	await _answer()
	check(not eyes.is_current(), "who sees the platoon from above")
	var small: SituationMap = game.get_node("LeaderScreen")._small_map
	await frames(2)
	check(small._marks.size() == 1 and small._marks[0].platoons.size() == war.units()[war.own_platoon().x].platoons.size() - 1, "their map shows the rest of the company")
	check(small._marks[0].located_at.size() == small._marks[0].platoons.size(), "every platoon on it fades by its own news")
	check(_shows_everyone(small), "all of it")
	check(small._enemies == war.enemies_known_here() and small._points.is_empty(), "and the enemies whom it reported")
	check(small._tank_guns == war.tank_guns_here(), "and the anti-tank gun next to it")
	await press_key(KEY_P)
	check(eyes.is_current() and war.post() == "platoon_leader", "P goes to their own eyes")
	await frames(3)
	check(_carried_is_clear(), "where what they carry stands clear of the squads")
	await press_key(KEY_P)
	check(not eyes.is_current(), "and back")
	await press_key(KEY_TAB)
	check(war.post() == "squad_leader" and war.own_squad() == own, "Tab goes back to the same squad")
	check(shows([war.relations().trust], game._leader._squads) and shows([war.relations().standing], game._leader._squads), "with what others think of its leader")

	await press_button("Division")
	await press_key(KEY_F4)
	await press_key(KEY_2)
	await press_button("Squad 4")
	check(war.post() == "squad_leader" and war.own_squad() == 3 and war.own_platoon().y == 1, "the General can lead any squad in person")
	var saved := war.save()
	war.load(saved)
	check(war.save() == saved and war.own_squad() == 3, "it can be saved")

	# Nobody may attack this platoon on the first day.
	await fast_forward_until(func() -> bool:
		if war.ending():
			game.start_next_day()
		return _fell_or_over() or not war.enemies_known_here().is_empty())
	check(not _fell_or_over(), "the platoon sees Soviets")
	war.set_paused(true)
	await press_key(KEY_M)
	await frames(2)
	check(_shows_everyone(map), "the whole platoon is still on the map")
	check(not map._enemies.is_empty() and map._enemies == war.enemies_known_here(), "who come onto the Squad Leader's map")
	var here := Vector2(war.leader_place())
	check(map._enemies.all(func(seen: Dictionary) -> bool: return here.distance_to(seen.at) < 1500.0), "from close to the platoon")
	await press_key(KEY_M)

	await fast_forward_until(_fell_or_over)
	check(war.is_paused() or war.player_has_fallen(), "time can be sped up in first person until the day is over")
	if war.ending():
		check(reads(DayEnd.RESULTS[war.ending()]) and reads(WarText.squad_order(war.order(), war.player_place())), "the day ends with what the squad did")

	_shoot_at_an_attack_on_others()
	_creep_up_on_soviets()
	await _watch_a_runner()


## Over the sights, the bullet goes where the front sight is, whatever the barrel does, and a shot leaves the
## view higher than it was.
func _check_the_aim(war: WarSession, eyes: FirstPerson) -> void:
	var is_true := true
	for _try in 3:
		await _until(func() -> bool: return war.seconds_until_ready() == 0.0)
		await frames(30)
		eyes.pitch = randf_range(0.02, 0.1)
		# The barrel is furthest from the middle of the view while the player turns.
		var turns := randf_range(20.0, 60.0) * (1.0 if randf() < 0.5 else -1.0)
		for _frame in 200:
			eyes.turn(Vector2(turns, 0.0))
			await frames(1)
			if _front_sight(war, eyes).distance_to(-eyes.global_basis.z) > 0.006:
				break
		var covers := _front_sight(war, eyes)
		var looks := -eyes.global_basis.z
		var before := _own_shots(war)
		eyes.fire(war)
		var fired := _own_shots(war).filter(func(shot: Vector3) -> bool: return shot not in before)
		is_true = is_true and fired.size() == 1 and covers.distance_to(looks) > 0.006
		is_true = is_true and eyes.global_position.direction_to(fired[0]).distance_to(covers) < 0.002
	check(is_true, "the front sight covers where the bullet goes")
	await _until(func() -> bool: return war.seconds_until_ready() == 0.0)
	eyes.pitch = 0.0
	await _click(MOUSE_BUTTON_LEFT)
	await frames(60)
	check(eyes.pitch > 0.005, "the muzzle stays up after a shot until the player pulls it down")
	await _until(func() -> bool: return war.seconds_until_ready() == 0.0)
	await press_key(KEY_SHIFT)
	await frames(60)
	check(eyes._handling.is_holding_breath(true) and eyes._handling.air() < 1.0, "Shift holds the breath over the sights")
	await release_key(KEY_SHIFT)


## Which way the front sight is from the player's eye.
func _front_sight(war: WarSession, eyes: FirstPerson) -> Vector3:
	return eyes.global_position.direction_to(eyes._rifle.global_transform * Vector3(0.0, 0.0, Rifle.MUZZLES[war.arm()]))


## Where the player's shots of this moment go through, as far off as the rear sight is set.
func _own_shots(war: WarSession) -> Array[Vector3]:
	var all := war.gunfire(war.player_spot(), 1.0, false)
	var own: Array[Vector3] = []
	for shot in range(0, all.size(), 8):
		if war.player_spot().distance_to(Vector2(all[shot], all[shot + 2])) < 0.1:
			own.append(Vector3(all[shot + 3], all[shot + 4], all[shot + 5]))
	return own


## Almost nothing stays on the screen, and O brings it back for a while.
func _check_the_screen(war: WarSession) -> void:
	var shows_the_order := func() -> bool: return reads(WarText.squad_order(war.order(), war.player_place()))
	await _until(func() -> bool: return not shows_the_order.call())
	check(not reads(WarText.clock(war.unix_time())) and shows([war.rounds()], game._eye_level._rifle), "only the rounds stay on the screen")
	await press_key(KEY_O)
	await frames(6)
	check(not war.is_paused() and shows_the_order.call() and reads(WarText.clock(war.unix_time())), "O shows the Order and the clock")
	await press_key(KEY_O)
	check(war.is_paused() and game._leader.waits_for_an_answer(), "and a second time lets the player answer")
	await press_button("Obey")


## Whatever the keys do shows in the player's own eyes.
func _check_the_moves(war: WarSession, eyes: FirstPerson) -> void:
	await frames(60)
	var stood := eyes.position
	await press_key(KEY_Z)
	await frames(60)
	check(war.lies() and eyes.position.y < stood.y - 0.5, "Z lies down")
	await press_key(KEY_Z)
	await frames(60)
	check(not war.lies() and absf(eyes.position.y - stood.y) < 0.05, "and gets up")
	for side: Array in [[KEY_E, 1.0], [KEY_Q, -1.0]]:
		await press_key(side[0])
		await frames(40)
		var right := (eyes.position - stood).dot(Basis(Vector3.UP, eyes.heading).x)
		check(right * side[1] > 0.2 and eyes.rotation.z * side[1] < 0.0, "%s leans to its side" % OS.get_keycode_string(side[0]))
		await release_key(side[0])
		await frames(40)
	check(eyes.position.distance_to(stood) < 0.05, "only while it is held")
	await press_key(KEY_SPACE)
	var highest := 0.0
	for _frame in 60:
		await frames(1)
		highest = maxf(highest, eyes.position.y - stood.y)
	check(not war.is_paused() and highest > 0.2 and absf(eyes.position.y - stood.y) < 0.05, "Space jumps")
	await press_key(KEY_ENTER)
	check(war.is_paused(), "Enter pauses")
	await press_key(KEY_SPACE)
	check(not war.is_paused(), "and Space goes on")


func _shows_everyone(map: SituationMap) -> bool:
	var ground := Rect2(Vector2.ZERO, map.size)
	return ground.has_point(map.spot(map._own)) and map._marks.all(func(mark: Dictionary) -> bool:
		return mark.platoons.all(func(at: Vector2i) -> bool: return ground.has_point(map.spot(at))))


## Fires at the nearest Soviets of an attack on another platoon until one of them falls.
func _shoot_at_an_attack_on_others() -> void:
	const SEEN_WITHIN := 390.0
	const FALLS_WITHIN := 3.0
	var war: WarSession = WarSession.start(7, "platoon_leader", true)
	for _moment in 9000:
		war.set_paused(false)
		var at := war.player_spot()
		var men := _places(war.other_men("soviets", at, SEEN_WITHIN))
		war.set_speed(240 if men.is_empty() else 1)
		war.advance(0.05)
		if men.is_empty() or war.seconds_until_ready() > 0.0:
			continue
		var beside := Vector2(men[0].x, men[0].z)
		if not range(8).all(func(turn: int) -> bool: return _is_everyone_drawn_once(war, beside + Vector2(60.0, 0.0).rotated(turn * PI / 4.0))):
			check(false, "men of another fight are drawn once, however close they are")
			return
		men = _places(war.other_men("soviets", at, SEEN_WITHIN))
		men.sort_custom(func(one: Vector3, other: Vector3) -> bool: return _away(one, at) < _away(other, at))
		var target := Vector2(men[0].x, men[0].z)
		var way := target - at
		var up := men[0].y + 0.9 - WarSession.ground_height(at) - war.player_eyes()
		while war.sight() < roundi(way.length()):
			war.set_sight(true)
		# The same shot into the sky and at him. Everything else goes the same way until a bullet hits.
		var before := war.save()
		var fallen: Array[int] = []
		for pitch: float in [1.2, atan2(up, way.length())]:
			check(war.load(before).is_empty(), "the moment before the shot can be played again")
			war.fire(atan2(-way.x, -way.y), pitch)
			# The bullet has to get there.
			war.set_paused(false)
			war.set_speed(1)
			for _step in 20:
				war.advance(0.05)
			fallen.append(_fallen_soviets(war, target, FALLS_WITHIN))
		if fallen[1] > fallen[0]:
			check(true, "a Soviet who attacks another platoon can be shot")
			return
	check(false, "a Soviet who attacks another platoon can be shot")


## Those close by and those further off are asked for apart.
func _is_everyone_drawn_once(war: WarSession, at: Vector2) -> bool:
	for kind: String in ["finn", "soviet"]:
		var everyone := war.people(kind, at, 0.0, 600.0).size()
		for close: float in [70.0, 100.0, 140.0, 200.0, 300.0]:
			if war.people(kind, at, 0.0, close).size() + war.people(kind, at, close, 600.0).size() != everyone:
				return false
	return true


func _fallen_soviets(war: WarSession, at: Vector2, within: float) -> int:
	const POSE := 12
	const DEAD := 5.0
	var men := war.people("soviet", at, 0.0, within)
	return range(0, men.size(), Men.ROW).filter(func(row: int) -> bool: return men[row + POSE] >= DEAD).size()


## Leaves the squad behind, creeps up on Soviets in the woods and throws grenades at them.
func _creep_up_on_soviets() -> void:
	const FURTHEST_THROW := 37.0
	const UP_HALF_WAY := 0.75
	var war: WarSession = WarSession.start(1, "squad_leader", true)
	var target := Vector2.INF
	var fallen_there := 0
	var was_shot_at := false
	for _moment in 40000:
		if war.is_paused():
			war.answer("obey")
			war.set_paused(false)
		var at := war.player_spot()
		if target != Vector2.INF:
			var gunfire := war.gunfire(at, 200.0, false)
			for shot in range(0, gunfire.size(), 8):
				was_shot_at = was_shot_at or at.distance_to(Vector2(gunfire[shot + 3], gunfire[shot + 5])) < 1.0
			was_shot_at = was_shot_at or war.player_has_fallen()
			if _fallen_soviets(war, target, 10.0) > fallen_there and was_shot_at:
				break
		var men := _places(war.other_men("soviets", at, 1200.0))
		men.sort_custom(func(one: Vector3, other: Vector3) -> bool: return _away(one, at) < _away(other, at))
		var away := INF if men.is_empty() else _away(men[0], at)
		# They come from the north.
		var way := Vector2.UP if at.y > 1900.0 else Vector2.ZERO
		if not men.is_empty():
			way = (Vector2(men[0].x, men[0].z) - at).normalized()
		war.set_speed(60 if away > 700.0 else 1)
		war.crouch(away < 150.0)
		war.walk(way if away > FURTHEST_THROW else Vector2.ZERO)
		if away <= FURTHEST_THROW and war.seconds_until_ready() == 0.0 and war.grenades() > 0:
			war.throw_grenade(atan2(-way.x, -way.y), UP_HALF_WAY)
			target = at + way * FURTHEST_THROW
			fallen_there = _fallen_soviets(war, target, 10.0)
		war.advance(0.1)
	check(target != Vector2.INF, "whoever crouches gets close to Soviets in the woods")
	check(target != Vector2.INF and _fallen_soviets(war, target, 10.0) > fallen_there, "a grenade kills some of them")
	check(was_shot_at, "and the others shoot back")


## Goes far off along the trench, and sees a Runner take a Report to the Platoon Leader.
func _watch_a_runner() -> void:
	var war: WarSession = WarSession.start(7, "squad_leader", true)
	war.answer("obey")
	war.set_paused(false)
	war.walk(war.along_the_line())
	for _moment in 1800:
		war.advance(0.05)
	war.walk(Vector2.ZERO)
	war.report("holding", war.squad_losses(), 1)
	war.advance(0.2)
	check(not war.reports()[-1].has_arrived, "a Report goes on foot when the Platoon Leader is too far away to hear")
	var runners := war.fighter_transforms("runners", false)
	check(runners.size() == 1, "one man runs with it")
	var view: BattlefieldView = game.get_node("Battlefield")
	view.show_moving(war, [], war.player_spot(), 100.0, true)
	check(view._people["runner"].count() == 1, "and is drawn as a Runner")
	for _moment in 1200:
		if war.reports()[-1].has_arrived or war.reports()[-1].is_lost:
			break
		war.advance(0.05)
	check(war.reports()[-1].has_arrived, "the Report is there once he is")


func _away(man: Vector3, from: Vector2) -> float:
	return Vector2(man.x, man.z).distance_to(from)


## Where everyone in the buffer of a MultiMesh is.
func _places(buffer: PackedFloat32Array) -> Array[Vector3]:
	var places: Array[Vector3] = []
	for row in range(0, buffer.size(), 12):
		places.append(Vector3(buffer[row + 3], buffer[row + 7], buffer[row + 11]))
	return places


## Runs along the trench to the nearest bunker.
func _walk_to_a_cache(war: WarSession, eyes: FirstPerson) -> void:
	var bunkers := war.bunker_transforms(false)
	var nearest := Vector2.INF
	for bunker: Transform3D in bunkers:
		var at := Vector2(bunker.origin.x, bunker.origin.z)
		if at.distance_to(war.player_spot()) < nearest.distance_to(war.player_spot()):
			nearest = at
	await press_key(KEY_W)
	for _frame in 1200:
		if war.found():
			break
		var way := nearest - war.player_spot()
		eyes.heading = atan2(-way.x, -way.y)
		await process_frame
	await release_key(KEY_W)
	await frames(10)


## Plays on and answers every Order.
func _fell_or_over() -> bool:
	_answer()
	return game.war.player_has_fallen() or game.war.ending() != ""


func _carried_is_clear() -> bool:
	var leader: LeaderScreen = game.get_node("LeaderScreen")
	var squads: Control = leader._panel(leader._squads.get_parent())
	return squads.is_visible_in_tree() and not (game.get_node("EyeLevel")._carried as Control).get_global_rect().intersects(squads.get_global_rect())


func _answer() -> void:
	if game.get_node("LeaderScreen").waits_for_an_answer():
		await press_button("Obey")


func _until(done: Callable) -> void:
	for _frame in 1200:
		if done.call():
			return
		await process_frame


func _look(by: Vector2) -> void:
	var event := InputEventMouseMotion.new()
	event.screen_relative = by
	Input.parse_input_event(event)
	await frames(2)


func _click(button: MouseButton) -> void:
	await _hold(button, true)
	await _hold(button, false)


func _hold(button: MouseButton, pressed: bool) -> void:
	var event := InputEventMouseButton.new()
	event.button_index = button
	event.pressed = pressed
	Input.parse_input_event(event)
	await frames(2)
