extends SceneTree
## Checks that the real game draws everyone, every bunker and every tree. Prints PASSED at the end only if every
## check held. Headless Godot doesn't keep the positions of what it draws, so this counts them.

const SAVE := "user://test-drawing.json"
const PEOPLE: Dictionary[String, int] = {"leader": 1, "soviet": 0}
const AWAY := Vector2(-3300.0, 3300.0)

var _battlefield: Node3D
var _failed := false


func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
	var game: Node3D = (load("res://main.tscn") as PackedScene).instantiate()
	game.save_path = SAVE
	game.war_time_per_frame = INF
	game.screens_rest_for = 0.0
	game.war = WarSession.start(7, "platoon_leader", true)
	root.add_child(game)
	_battlefield = game.get_node("Battlefield")
	await process_frame

	for kind in PEOPLE:
		_check(_battlefield._people[kind].count() == PEOPLE[kind], "%s: %d are drawn" % [kind, PEOPLE[kind]])
	var here_now: Vector2 = game.war.player_spot()
	var own := func(from: float, to: float) -> int:
		return (game.war.people("finn", here_now, from, to).size() + game.war.people("runner", here_now, from, to).size()) / Men.ROW
	_check(own.call(0.0, 150.0) >= 37, "the whole platoon is drawn")
	_check(own.call(0.0, 40.0) + own.call(40.0, 150.0) == own.call(0.0, 150.0), "and everyone once, close by or far off")
	_check((_battlefield.get_node("Ruins") as MultiMeshInstance3D).multimesh.instance_count == 0, "no bunker is a ruin yet")
	var bunkers := (_battlefield.get_node("Bunkers") as MultiMeshInstance3D).multimesh
	_check(bunkers.instance_count == 2 * game.war.strongpoints().size(), "every strongpoint of the map has its two bunkers")
	_check(_battlefield._tank_guns.multimesh.instance_count == 2, "the regiment has two anti-tank guns")
	for corner: Vector2i in _battlefield._pieces:
		if _trees_on(_battlefield._pieces[corner]) != WarSession.tree_places(corner, LandMesh.SIDE).size():
			_check(false, "the ground has the trees of the map at %s" % corner)

	var light: Daylight = game.get_node("Daylight")
	light.show_time(12 * 3600)
	_check(light.sight() == Daylight.SEES_BY_DAY, "men see far at noon")
	for hour: float in [0.0, 8.25, 16.0, 23.0]:
		light.show_time(int(hour * 3600))
		_check(is_equal_approx(light.sight(), Daylight.SEES_BY_NIGHT), "and only as far as the AI at %.2f" % hour)

	var width: float = game.war.strongpoint_widths()[0]
	var whole := WorksMesh.posts(width, []).size()
	_check(WorksMesh.posts(width, [0.0]).size() < whole, "flattened barbed wire has fewer posts")
	_check(WorksMesh.strands(width, [0.0]).size() < WorksMesh.strands(width, []).size(), "and fewer strands")

	var here: Array = _battlefield._pieces.keys()
	for _frame in 200:
		_battlefield.show_ground(AWAY)
	var there: Array = _battlefield._pieces.keys()
	_check(there.any(func(corner: Vector2i) -> bool: return corner not in here), "the ground is loaded wherever the camera goes")
	_check(there.all(func(corner: Vector2i) -> bool: return _battlefield._from_piece(corner, Vector2(-AWAY.x, AWAY.y)) <= BattlefieldView.KEEPS_WITHIN), "and what is far away goes")

	_check(_trees_drawn() > 0, "there are trees behind Summa")
	game.save_war()
	var loaded: Vector2i = game.war.leader_place()
	game.war.march(Vector2i(3300, 3300))
	for _step in 2000:
		game.war.set_speed(60)
		game.war.advance(0.25)
	_check(Vector2(game.war.leader_place()).distance_to(Vector2(3300, 3300)) < 10.0, "the platoon marches to a place")
	_check(not game.war.trucks("finns", Vector2.ZERO, 9000.0).is_empty(), "trucks can be seen")
	_check(game.war.trucks("finns", AWAY, 1.0).is_empty(), "but only those close by")
	_check(not game.war.sleds("finns", Vector2.ZERO, 9000.0).is_empty(), "sleds can be seen")
	_check(game.war.sleds("finns", AWAY, 1.0).is_empty(), "but only those close by")
	_check(_places(game.war.sleds("finns", Vector2.ZERO, 9000.0)).all(func(sled: Vector2) -> bool: return _places(game.war.trucks("finns", Vector2.ZERO, 9000.0)).all(func(truck: Vector2) -> bool: return sled.distance_to(truck) > 3.0)), "and none stands in a truck")
	_check(not game.war.other_men("finns", AWAY, 900.0).is_empty(), "the other platoons are around")
	game.load_war()
	DirAccess.remove_absolute(SAVE)
	_check(game.war.leader_place() == loaded, "loading brings back where it was")

	var sounds := Sounds.new()
	sounds._hear_shots(PackedFloat32Array([0.0, 0.0, 90.0, 0.0, 0.0, 200.0, 0.02, 0.0]), 0.0200000003)
	_check(sounds._under_way.is_empty(), "a shot that was heard at the last moment isn't heard again")
	var told := [0]
	sounds.lost.connect(func() -> void: told[0] += 1)
	for silent_for: float in [0.1, 4.0, 5.0]:
		sounds._notice_silence(silent_for)
	_check(told[0] == 1, "the player is told once when the sound output is gone")
	sounds.free()

	if not _failed:
		print("PASSED")
	quit(1 if _failed else 0)


func _trees_drawn() -> int:
	var count := 0
	for piece: MeshInstance3D in _battlefield._pieces.values():
		count += _trees_on(piece)
	return count


## Spruces and pines, without the simpler ones that stand in for them far away.
func _trees_on(piece: MeshInstance3D) -> int:
	return piece.get_child(0).multimesh.instance_count + piece.get_child(LandMesh.TREES_A_KIND).multimesh.instance_count


func _check(held: bool, what: String) -> void:
	print("ok: " if held else "FAILED: ", what)
	_failed = _failed or not held


## Where everything in a MultiMesh buffer stands.
func _places(buffer: PackedFloat32Array) -> Array:
	return range(0, buffer.size(), 12).map(func(start: int) -> Vector2: return Vector2(buffer[start + 3], buffer[start + 11]))
